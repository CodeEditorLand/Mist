//! # Registry::New: an empty dispatch table
//!
//! ## Contract
//!
//! - `New() -> Arc<Struct>`: an empty registry with no methods and no fallback.
//!
//! ## Limits
//!
//! - No fallback is installed; unregistered methods answer `Unknown method`.

impl WebSocketRegistry {

	/// An empty registry: no methods, no fallback.
	pub fn New() -> Arc<Self> { Arc::new(Self::default()) }
}

use std::sync::Arc;

use super::WebSocketRegistry;
