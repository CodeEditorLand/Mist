//! # Client::Notify: send a one-way notification
//!
//! ## Contract
//!
//! - `notify(<Method>, <Params>) -> Result<(), String>`: sends `{id: null,
//!   method, params}` with no response expected.
//!
//! ## Limits
//!
//! - Refuses after close with `Err("connection closed")`.

impl WebSocketClient {

	/// Sends a one-way notification (no response expected).
	///
	/// # Parameters
	///
	/// * `Method` - The JSON-RPC method name.
	/// * `Params` - The JSON parameter value.
	///
	/// # Returns
	///
	/// `Ok(())` on success, or an error `String`.
	pub async fn notify(
		&self,

		Method:&str,

		Params:Value,
	) -> Result<(), String> {
		if self.Closed.load(Ordering::Relaxed) {
			return Err("connection closed".into());
		}

		let Text = serde_json::json!({ "id": Value::Null, "method": Method, "params": Params }).to_string();

		M!(self.Sink
			.lock()
			.await
			.send(Message::Text(Utf8Bytes::from(Text)))
			.await
			|> Text)
	}
}

use std::sync::atomic::Ordering;

use futures_util::SinkExt;

use serde_json::Value;

use tokio_tungstenite::tungstenite::{Message, Utf8Bytes};

use super::WebSocketClient;
