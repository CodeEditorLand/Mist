//! # Registry::Register: register one method handler
//!
//! ## Contract
//!
//! - `Register(<Method>, <Handler>)`: inserts a handler for one method name,
//!   replacing any earlier one (mechanism: `BBTreeMap::insert`).
//!
//! ## Limits
//!
//! - No duplicate check: a second registration replaces the first.

impl WebSocketRegistry {
	/// Registers a handler for one method name, replacing any earlier one.
	pub async fn Register(
		&self,

		Method: String,

		Handler: Handler::WebSocketHandlerType,
	) {
		let _ = self.Handlers.insert(Method, Handler);
	}
}

use super::{super::Handler, WebSocketRegistry};
