//! # WebSocket::Connection: one accepted connection
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Secret>, <Registry>) -> Result<()>`: accepts the upgrade
//!   (`accept_hdr_async` with `Authorize::Fn` when `Secret` is `Some`, else
//!   `accept_async`), then reads frames until close.
//! - `MUST NOT` answer a notification: an envelope with a null `id` is
//!   dispatched but no frame is sent (mechanism: `if Identifier.is_null() {
//!   continue }`).
//! - Dispatches `method` through `Registry::Lookup`, then
//!   `Registry::LookupDefault`, and otherwise answers `{"error": "Unknown
//!   method: <Method>", "id": <Identifier>}` (mechanism: `match`).
//! - Refuses a rejected upgrade as `Err` from `accept_hdr_async` (mechanism:
//!   `Result`).
//! - `MUST NOT` die on a bad frame: a parse error is logged and the next frame
//!   is read; binary frames are ignored; a read or send error ends the loop
//!   (mechanism: `match` arms).
//! - A text frame that parses as a JSON array is a JSON-RPC 2.0 batch
//!   (mechanism: `Value::Array` arm in `Process::Fn`): every element is
//!   dispatched, and the reply is a JSON array of the non-notification
//!   responses. A batch of notifications alone sends nothing; an empty array
//!   answers one `Invalid Request` (`-32600`, null `id`); a non-object element
//!   answers one `Invalid Request` of its own. A single envelope is handled
//!   unchanged.
//!
//! ## Limits
//!
//! - A notification's handler still runs; its result is discarded.
//! - Binary frames carry no method dispatch: they are logged at trace and
//!   skipped.
//! - Batch entries run sequentially in frame order, and a malformed element
//!   does not stop the remaining entries.

#[path = "Connection/Dispatch.rs"]
mod Dispatch;

#[path = "Connection/InvalidRequest.rs"]
mod InvalidRequest;

#[path = "Connection/Process.rs"]
mod Process;

#[cfg(test)]
#[path = "Connection/Tests.rs"]
mod Tests;

/// Accepts one WebSocket connection, dispatches its JSON-RPC frames and
/// returns when the connection closes.
///
/// # Errors
///
/// Returns `Err` when the upgrade handshake fails.
pub(crate) async fn Fn(
	Stream:TcpStream,

	Secret:Option<Secret::WebSocketSecret>,

	Registry:Arc<Registry::WebSocketRegistry>,
) -> Result<()> {
	let (mut Sink, mut Source) = match Secret {
		Some(Secret) => {
			let ExpectedHex = Secret.AsHex();

			accept_hdr_async(
				Stream,
				move |RequestValue:&Request, ResponseValue:Response| {
					Authorize::Fn(RequestValue, ResponseValue, &ExpectedHex)
				},
			)
			.await?
		},

		None => accept_async(Stream).await?,
	}
	.split();

	while let Some(MessageResult) = Source.next().await {
		match M!(Take_Ok(MessageResult, M, Error, {
			tracing::debug!(target: "Mist::WebSocket", "frame read error: {}", Error);

			break;
		})) {
			Message::Text(Text) => {
				let Some(Response) = Process::Fn(
					{
						let Eliminated:Value = M!(Take_Ok(
							serde_json::from_str(&Text),
							V,
							Error,
							{
								tracing::debug!(target: "Mist::WebSocket", "bad text frame: {}", Error);

								continue;
							}
						));

						Eliminated
					},
					&Registry,
				)
				.await
				else {
					continue;
				};

				match Sink
					.send(Message::Text(Utf8Bytes::from(Response.to_string())))
					.await
				{
					Err(Error) => {
						tracing::debug!(target: "Mist::WebSocket", "send error: {}", Error);

						break;
					},

					Ok(_) => {},
				}
			},

			Message::Binary(Bytes) => {
				tracing::trace!(target: "Mist::WebSocket", "binary frame ({} bytes) ignored - reserved for phase 2", Bytes.len());
			},

			Message::Close(_) => break,

			_ => {},
		}
	}

	Ok(())
}

use std::sync::Arc;

use anyhow::Result;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio_tungstenite::{
	accept_async,
	accept_hdr_async,
	tungstenite::{
		Message,
		Utf8Bytes,
		handshake::server::{Request, Response},
	},
};

use super::{
	super::Dispatch::{Authorize, Registry},
	Secret,
};
