//! # Registry::LookupDefault: read the fallback handler
//!
//! ## Contract
//!
//! - `LookupDefault() -> Option<Fallback::WebSocketFallback>`: returns the fallback, if one
//!   is registered.
//!
//! ## Limits
//!
//! - Read-only; returns a cloned fallback.

impl WebSocketRegistry {

	/// The fallback, if one is registered.
	pub async fn LookupDefault(&self) -> Option<Fallback::WebSocketFallback> {
		self.DefaultHandler.read().await.clone()
	}
}

use super::{super::Fallback, WebSocketRegistry};
