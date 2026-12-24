//! # Registry::LookupDefault: read the fallback handler
//!
//! ## Contract
//!
//! - `LookupDefault() -> Option<Fallback::Type>`: returns the fallback, if one
//!   is registered.
//!
//! ## Limits
//!
//! - Read-only; returns a cloned fallback.

use super::super::Fallback;
use super::Struct;

impl Struct {
	/// The fallback, if one is registered.
	pub async fn LookupDefault(&self) -> Option<Fallback::Type> {
		self.DefaultHandler.read().await.clone()
	}
}
