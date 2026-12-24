//! # Connection::Process: answer one parsed text frame
//!
//! ## Contract
//!
//! - `Fn(<Envelope>, <Registry>) -> Option<Value>`: a JSON array is a
//!   JSON-RPC 2.0 batch, any other value is a single envelope; returns `None`
//!   when nothing must be sent.
//! - A batch of notifications alone sends nothing; an empty array answers one
//!   `Invalid Request` (`-32600`); a non-object element answers one
//!   `Invalid Request` of its own.
//!
//! ## Limits
//!
//! - Batch entries run sequentially in frame order, and a malformed element
//!   does not stop the remaining entries.

use std::sync::Arc;

use serde_json::Value;

use super::super::super::Dispatch::Registry;
use super::Dispatch;
use super::InvalidRequest;

/// Answers one parsed text frame: a JSON array is a JSON-RPC 2.0 batch, any
/// other value is a single envelope. Returns `None` when nothing must be sent.
pub(super) async fn Fn(
	Envelope:Value,

	Registry:&Arc<Registry::Struct>,
) -> Option<Value> {
	match Envelope {
		Value::Array(Items) => {
			if Items.is_empty() {
				return Some(InvalidRequest::Fn());
			}

			let mut Responses = Vec::new();

			for Item in Items {
				if !Item.is_object() {
					Responses.push(InvalidRequest::Fn());

					continue;
				}

				if let Some(Response) = Dispatch::Fn(Item, Registry).await {
					Responses.push(Response);
				}
			}

			if Responses.is_empty() {
				None
			} else {
				Some(Value::Array(Responses))
			}
		},

		Other => Dispatch::Fn(Other, Registry).await,
	}
}
