//! # WebSocket::Fallback: the catch-all handler
//!
//! ## What this is
//!
//! One closure that receives the method name alongside the params, so a single
//! handler can forward any unregistered method into an existing dispatcher.
//!
//! ## What it refuses
//!
//! - A silent unknown method: a registry with no fallback answers the caller
//!   with `Unknown method` rather than dropping the frame.

use std::sync::Arc;

use futures_util::future::BoxFuture;
use serde_json::Value;

pub type Type = Arc<
	dyn Fn(
			String,

			Value,
		)
			-> BoxFuture<'static, Result<Value, String>>
		+ Send
		+ Sync,
>;
