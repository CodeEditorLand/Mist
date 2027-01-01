//! # Client::IsClosed: report the closed flag
//!
//! ## Contract
//!
//! - `IsClosed() -> bool`: returns `true` once the reader task has ended.
//!
//! ## Limits
//!
//! - Reads the relaxed atomic flag only; it does not probe the socket.

impl WebSocketClient {

	/// Returns `true` if the WebSocket connection has been closed.
	///
	/// Once closed, further [`invoke`](Self::invoke) and
	/// [`notify`](Self::notify) calls return
	/// `Err("connection closed")` immediately. A new `Struct` must be
	/// created via [`Connect`](Self::Connect) to re-establish the
	/// channel.
	pub fn IsClosed(&self) -> bool { self.Closed.load(Ordering::Relaxed) }
}

use std::sync::atomic::Ordering;

use super::WebSocketClient;
