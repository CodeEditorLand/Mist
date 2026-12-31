//! # Connection::Dispatch: dispatch one JSON-RPC envelope
//!
//! ## Contract
//!
//! - `Fn(<Envelope>, <Registry>) -> Option<Value>`: dispatches `method` through
//!   `Registry::Lookup`, then `Registry::LookupDefault`, and otherwise answers
//!   `{"error": "Unknown method: <Method>", "id": <Identifier>}`.
//! - `MUST NOT` answer a notification: an envelope with a null `id` is
//!   dispatched but returns `None`.
//!
//! ## Limits
//!
//! - A notification's handler still runs; its result is discarded.

/// Dispatches one JSON-RPC envelope. Returns `None` for a notification or a
/// missing method; the handler still runs for a notification.
pub(super) async fn Fn(
	Envelope:Value,

	Registry:&Arc<Registry::WebSocketRegistry>,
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

use std::sync::Arc;

use serde_json::Value;

use super::super::super::Dispatch::Registry;
