//! # Client::Connect: dial a Mist WebSocket server
//!
//! ## Contract
//!
//! - `Connect(<Address>) -> Result<Arc<Struct>>`: dials `Address` and spawns
//!   the background reader task through `FromStream`.
//!
//! ## Limits
//!
//! - The TLS wrapper is a no-op for `ws://`; no retry or backoff.

impl WebSocketClient {

	/// Connects to a Mist WebSocket server at `Address`
	/// (e.g. `ws://127.0.0.1:5051`). Spawns a background reader
	/// task that drains incoming frames and resolves pending
	/// requests.
	///
	/// # Parameters
	///
	/// * `Address` - The WebSocket server URL (ws:// or wss:// scheme).
	///
	/// # Returns
	///
	/// A new `Struct` wrapped in `Arc`.
	pub async fn Connect(Address:&str) -> Result<Arc<Self>> {
		let (Stream, _Response) = connect_async(Address).await?;

		Ok(Self::FromStream(Stream, Address.to_string(), None))
	}
}

use std::sync::Arc;

use anyhow::Result;

use tokio_tungstenite::connect_async;

use super::WebSocketClient;
