//! # Connection::Tests::EchoRegistry: the in-memory echo registry fixture
//!
//! ## Contract
//!
//! - `Fn() -> Arc<Registry::WebSocketRegistry>`: a registry with one `Echo` method that
//!   returns its params unchanged.
//!
//! ## Limits
//!
//! - Test fixture only; no fallback is registered.

pub(super) async fn Fn() -> Arc<Registry::WebSocketRegistry> {

	let Registry = Registry::WebSocketRegistry::New();

	Registry
		.Register("Echo".to_string(), {
			let Eliminated:Handler::WebSocketHandlerType =
				Arc::new(|Params| Box::pin(async move { Ok(Params) }));

			Eliminated
		})
		.await;

	Registry
}

use std::sync::Arc;

use crate::WebSocket::{Handler, Registry};
