//! # WebSocket::Connection: one accepted connection
//!
//! ## What this is
//!
//! Accepts the upgrade (with the authorizer when a secret is configured), then
//! reads frames until the peer closes: each text frame is a JSON envelope whose
//! method is dispatched through the registry, and a request with a non-null id
//! is answered. Notifications are not answered.
//!
//! ## What it refuses
//!
//! - A bad frame that kills the connection: a parse error is logged and the
//!   next frame is read.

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

use super::{Authorize, Registry, Secret};

pub(crate) async fn Fn(
	Stream:TcpStream,

	Secret:Option<Secret::Struct>,

	Registry:Arc<Registry::Struct>,
) -> Result<()> {
	let WebSocketStream = match Secret {
		Some(Secret) => {
			let ExpectedHex = Secret.as_hex();

			accept_hdr_async(
				Stream,
				move |RequestValue:&Request, ResponseValue:Response| {
					Authorize::Fn(RequestValue, ResponseValue, &ExpectedHex)
				},
			)
			.await?
		},

		None => accept_async(Stream).await?,
	};

	let (mut Sink, mut Source) = WebSocketStream.split();

	while let Some(MessageResult) = Source.next().await {
		let Message = match MessageResult {
			Ok(M) => M,

			Err(Error) => {
				tracing::debug!(target: "Mist::WebSocket", "frame read error: {}", Error);

				break;
			},
		};

		match Message {
			Message::Text(Text) => {
				let Envelope:Value = match serde_json::from_str(&Text) {
					Ok(V) => V,

					Err(Error) => {
						tracing::debug!(target: "Mist::WebSocket", "bad text frame: {}", Error);

						continue;
					},
				};

				let Method = Envelope
					.get("method")
					.and_then(|V| V.as_str())
					.unwrap_or("");

				let Identifier = (Envelope)
					.get("id")
					.cloned()
					.unwrap_or(::serde_json::Value::Null);

				let Params = Envelope
					.get("params")
					.cloned()
					.unwrap_or(Value::Array(vec![]));

				if Method.is_empty() {
					continue;
				}

				let Handler = Registry.Lookup(Method).await;

				let Response = match Handler {
					Some(H) => {
						match H(Params).await {
							Ok(Value) => {
								serde_json::json!({ "id": Identifier, "result": Value })
							},

							Err(ErrorMessage) => {
								serde_json::json!({ "id": Identifier, "error": ErrorMessage })
							},
						}
					},

					None => {
						match Registry.LookupDefault().await {
							Some(Default) => {
								match Default(Method.to_string(), Params).await
								{
									Ok(Value) => {
										serde_json::json!({ "id": Identifier, "result": Value })
									},

									Err(ErrorMessage) => {
										serde_json::json!({ "id": Identifier, "error": ErrorMessage })
									},
								}
							},

							None => {
								serde_json::json!({
									"id": Identifier,
									"error": format!("Unknown method: {}", Method),
								})
							},
						}
					},
				};

				if Identifier.is_null() {
					// Notification - no response expected.
					continue;
				}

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
