//! # WebSocket::Handler: the per-method handler
//!
//! ## Contract
//!
//! - `Type = Arc<dyn Fn(<Params>) -> BoxFuture<'static, Result<Value, String>>
//!   + Send + Sync>`: one handler per JSON-RPC method, receiving the params
//!   value and resolving to the result value or an error string.
//!
//! ## Limits
//!
//! - Declaration only: no dispatch or registration; `Registry` stores handlers
//!   and `Connection::Fn` invokes them.
//! - The return is a boxed future, so a blocking handler must spawn instead of
//!   blocking the frame loop.

/// Per-method JSON-RPC handler receiving the params value.
pub type WebSocketHandlerType = Arc<
	dyn Fn(Value) -> BoxFuture<'static, Result<Value, String>> + Send + Sync,

>;

use std::sync::Arc;

use futures_util::future::BoxFuture;

use serde_json::Value;
