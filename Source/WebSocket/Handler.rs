//! # WebSocket::Handler: the per-method handler
//!
//! ## What this is
//!
//! One closure per JSON-RPC method: it receives the params value and resolves to
//! the result value or an error string.
//!
//! ## What it refuses
//!
//! - A blocking handler: the return is a boxed future, so a handler that would
//!   block the frame loop must spawn instead.

use std::sync::Arc;

use futures_util::future::BoxFuture;
use serde_json::Value;

pub type Type = Arc<
	dyn Fn(
			Value,
		)
			-> BoxFuture<'static, Result<Value, String>>
		+ Send
		+ Sync,
>;
