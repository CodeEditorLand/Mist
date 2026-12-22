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
//!   (mechanism: `Value::Array` arm in `Process`): every element is dispatched,
//!   and the reply is a JSON array of the non-notification responses. A batch
//!   of notifications alone sends nothing; an empty array answers one `Invalid
//!   Request` (`-32600`, null `id`); a non-object element answers one `Invalid
//!   Request` of its own. A single envelope is handled unchanged.
//!
//! ## Limits
//!
//! - A notification's handler still runs; its result is discarded.
//! - Binary frames carry no method dispatch: they are logged at trace and
//!   skipped.
//! - Batch entries run sequentially in frame order, and a malformed element
//!   does not stop the remaining entries.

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

/// Accepts one WebSocket connection, dispatches its JSON-RPC frames and
/// returns when the connection closes.
///
/// # Errors
///
/// Returns `Err` when the upgrade handshake fails.
pub(crate) async fn Fn(
	Stream:TcpStream,

	Secret:Option<Secret::Struct>,

	Registry:Arc<Registry::Struct>,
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
				let Some(Response) = Process(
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

/// Answers one parsed text frame: a JSON array is a JSON-RPC 2.0 batch, any
/// other value is a single envelope. Returns `None` when nothing must be sent.
async fn Process(
	Envelope:Value,

	Registry:&Arc<Registry::Struct>,
) -> Option<Value> {

	match Envelope {
		Value::Array(Items) => {
			if Items.is_empty() {
				return Some(InvalidRequest());
			}

			let mut Responses = Vec::new();

			for Item in Items {
				if !Item.is_object() {
					Responses.push(InvalidRequest());

					continue;
				}

				if let Some(Response) = Dispatch(Item, Registry).await {
					Responses.push(Response);
				}
			}

			if Responses.is_empty() {
				None
			} else {
				Some(Value::Array(Responses))
			}
		},

		Other => Dispatch(Other, Registry).await,
	}
}

/// Dispatches one JSON-RPC envelope. Returns `None` for a notification or a
/// missing method; the handler still runs for a notification.
async fn Dispatch(
	Envelope:Value,

	Registry:&Arc<Registry::Struct>,
) -> Option<Value> {

	let Method = M!(Envelope |> Key("method") |> Texted |> Or(""));

	let Identifier = M!(Envelope |> Key("id") |> Clone |> Null);

	let Params =
		M!(Envelope |> Key("params") |> Clone |> Or(Value::Array(vec![])));

	if Method.is_empty() {
		return None;
	}

	let Response = match Registry.Lookup(Method).await {
		Some(H) => {
			match H(Params).await {
				Ok(Value) => {
					serde_json::json!({ "id": Identifier, "result": Value })
				},

				Err(ErrorMessage) => {
					serde_json::json!({ "error": ErrorMessage, "id": Identifier })
				},
			}
		},

		None => {
			match Registry.LookupDefault().await {
				Some(Default) => {
					match Default(Method.to_string(), Params).await {
						Ok(Value) => {
							serde_json::json!({ "id": Identifier, "result": Value })
						},

						Err(ErrorMessage) => {
							serde_json::json!({ "error": ErrorMessage, "id": Identifier })
						},
					}
				},

				None => {
					serde_json::json!({
						"error": format!("Unknown method: {}", Method),
						"id": Identifier,
					})
				},
			}
		},
	};

	if Identifier.is_null() {
		// Notification - no response expected.
		return None;
	}

	Some(Response)
}

/// The JSON-RPC 2.0 `Invalid Request` error response (`-32600`, null id).
fn InvalidRequest() -> Value {

	serde_json::json!({
		"error": { "code": -32600, "message": "Invalid Request" },
		"id": null,
	})
}

#[cfg(test)]
mod Tests {
	use super::*;

	async fn EchoRegistry() -> Arc<Registry::Struct> {
		let Registry = Registry::Struct::New();

		Registry
			.Register("Echo".to_string(), {
				let Eliminated:super::super::Handler::Type =
					Arc::new(|Params| Box::pin(async move { Ok(Params) }));

				Eliminated
			})
			.await;

		Registry
	}

	#[test]
	fn BatchRepliesWithNonNotificationResponses() {
		tokio_test::block_on(async {
			let Registry = EchoRegistry().await;

			let Response = Process(
				serde_json::json!([
					{ "id": 1, "method": "Echo", "params": "a" },

					{ "id": 2, "method": "Echo", "params": "b" },

					{ "method": "Echo", "params": "c" },
				]),

				&Registry,
			)
			.await
			.expect("batch reply");

			let Items = Response.as_array().expect("array reply");

			assert_eq!(Items.len(), 2);

			assert_eq!(Items[0], serde_json::json!({ "id": 1, "result": "a" }));

			assert_eq!(Items[1], serde_json::json!({ "id": 2, "result": "b" }));
		});
	}

	#[test]
	fn NotificationOnlyBatchSendsNothing() {
		tokio_test::block_on(async {
			assert!(
				Process(
					serde_json::json!([
						{ "method": "Echo", "params": "a" },

						{ "method": "Echo", "params": "b" },
					]),

					&EchoRegistry().await
				)
				.await
				.is_none()
			);
		});
	}

	#[test]
	fn EmptyBatchAnswersInvalidRequest() {
		tokio_test::block_on(async {
			let Registry = EchoRegistry().await;

			let Response = Process(serde_json::json!([]), &Registry)
				.await
				.expect("invalid request reply");

			assert_eq!(Response["id"], Value::Null);

			assert_eq!(Response["error"]["code"], -32600);

			assert_eq!(Response["error"]["message"], "Invalid Request");
		});
	}

	#[test]
	fn SingleEnvelopeIsUnchanged() {
		tokio_test::block_on(async {
			assert_eq!(
				Process(
					serde_json::json!({ "id": 7, "method": "Echo", "params": "hi" }),

					&EchoRegistry().await
				)
				.await
				.expect("single reply"),

				serde_json::json!({ "id": 7, "result": "hi" })
			);
		});
	}
}
