//! # Registry::Lookup: read one method handler
//!
//! ## Contract
//!
//! - `Lookup(<Method>) -> Option<Handler::WebSocketHandlerType>`: returns the
//!   registered handler for `Method`, if any.
//!
//! ## Limits
//!
//! - Read-only; returns a cloned handler, so concurrent lookups never serialise
//!   on dispatch.

impl WebSocketRegistry {
	/// The handler for `Method`, if one is registered.
	pub async fn Lookup(
		&self,

		Method: &str,
	) -> Option<Handler::WebSocketHandlerType> {
		self.Handlers.get_cloned(Method)
	}
}

use super::{super::Handler, WebSocketRegistry};
