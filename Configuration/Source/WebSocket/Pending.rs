//! # WebSocket::Pending: the in-flight request map
//!
//! ## Contract
//!
//! - `Type = Arc<BBTreeMap<u64, oneshot::Sender<Result<Value, String>>>>`: maps
//!   a request identifier to the oneshot that settles it.
//! - `MUST` settle each request once: a reply, the disconnect drain, a send
//!   failure, a cancellation and a deadline each remove the entry, and `remove`
//!   returns the sender to exactly one caller (mechanism: `BBTreeMap::remove`
//!   returning `Option`).
//!
//! ## Limits
//!
//! - Declaration only: the map holds no settle logic; `Client::WebSocketClient` and its
//!   reader task own the removal paths, and a removal that finds nothing is
//!   warned about by those callers.

/// In-flight request map from request identifier to its reply channel.
pub type WebSocketPending = Arc<BBTreeMap<u64, oneshot::Sender<Result<Value, String>>>>;

use std::sync::Arc;

use bbtree::BBTreeMap;

use serde_json::Value;

use tokio::sync::oneshot;
