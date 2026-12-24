//! # Connection::Tests::EchoRegistry: the in-memory echo registry fixture
//!
//! ## Contract
//!
//! - `Fn() -> Arc<Registry::Struct>`: a registry with one `Echo` method that
//!   returns its params unchanged.
//!
//! ## Limits
//!
//! - Test fixture only; no fallback is registered.

use std::sync::Arc;

use crate::WebSocket::Handler;
use crate::WebSocket::Registry;

pub(super) async fn Fn() -> Arc<Registry::Struct> {
	let Registry = Registry::Struct::New();

	Registry
		.Register("Echo".to_string(), {
			let Eliminated:Handler::Type =
				Arc::new(|Params| Box::pin(async move { Ok(Params) }));

			Eliminated
		})
		.await;

	Registry
}
