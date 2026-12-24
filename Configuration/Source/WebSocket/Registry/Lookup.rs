//! # Registry::Lookup: read one method handler
//!
//! ## Contract
//!
//! - `Lookup(<Method>) -> Option<Handler::Type>`: returns the registered
//!   handler for `Method`, if any.
//!
//! ## Limits
//!
//! - Read-only; returns a cloned handler, so concurrent lookups never
//!   serialise on dispatch.

use super::super::Handler;
use super::Struct;

impl Struct {
	/// The handler for `Method`, if one is registered.
	pub async fn Lookup(&self, Method:&str) -> Option<Handler::Type> {
		self.Handlers.get_cloned(Method)
	}
}
