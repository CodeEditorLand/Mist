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

use super::super::Handler;
use super::Struct;

impl Struct {
	/// Registers a handler for one method name, replacing any earlier one.
	pub async fn Register(&self, Method:String, Handler:Handler::Type) {
		let _ = self.Handlers.insert(Method, Handler);
	}
}
