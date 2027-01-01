//! # WebSocket::Fallback: the catch-all handler
//!
//! ## Contract
//!
//! - `Type = Arc<dyn Fn(<Method>, <Params>) -> BoxFuture<'static, Result<Value,
//!   String>> + Send + Sync>`: one closure that receives the method name
//!   alongside the params.
//! - `MUST` accept any method name, so one fallback can route unregistered
//!   methods into an existing dispatcher (mechanism: `String` method
//!   parameter).
//!
//! ## Limits
//!
//! - Declaration only: no dispatch or storage; `Registry` holds the fallback
//!   and `Connection::Fn` invokes it.
//! - A registry with no fallback answers `Unknown method` rather than dropping
//!   the frame (mechanism: `Connection::Fn` `None` arm).

/// Catch-all handler that receives the method name alongside the params.
pub type WebSocketFallback = Arc<
	dyn Fn(String, Value) -> BoxFuture<'static, Result<Value, String>>
		+ Send
		+ Sync,

>;

use std::sync::Arc;

use futures_util::future::BoxFuture;

use serde_json::Value;
