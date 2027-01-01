//! # Client::Invoke: send a request and await its reply
//!
//! ## Contract
//!
//! - `invoke(<Method>, <Params>) -> Result<Value, String>`: sends `{id, method,
//!   params}` with a fresh id and waits for the reply or the deadline.
//! - `MUST` settle every pending request exactly once: a reply, the disconnect
//!   drain (`Err("connection closed")`), a send failure, a cancellation and a
//!   deadline each remove the entry from the shared map (mechanism:
//!   `BBTreeMap::remove` + `Result`).
//! - Refuses a call after close with
//!   `Error::WebSocketErrorEnum::ConnectionClosed`, a send failure with
//!   `Error::WebSocketErrorEnum::SendFailed`, a dropped response channel with
//!   `Error::WebSocketErrorEnum::Cancelled`, and a deadline with
//!   `Error::WebSocketErrorEnum::Timeout` naming the method, identifier and
//!   millis.
//!
//! ## Limits
//!
//! - A timed-out request may still run on the peer: a late reply is warned
//!   about and dropped.
//! - `MUST NOT` outlive its request: the deadline is local to `invoke`'s
//!   future, so no timer survives a settled request.

impl WebSocketClient {
	/// Invokes a remote method.
	///
	/// Returns the result Value or an error string. Pending requests
	/// are tracked by identifier. A reply resolves the request; a
	/// disconnect drain yields `Err("connection closed")`. If the peer
	/// stays connected but silent, the request times out after
	/// `Timeout::Const::Const` with a typed
	/// [`Error::WebSocketErrorEnum::Timeout`] message instead of remaining
	/// pending forever.
	///
	/// # Parameters
	///
	/// * `Method` - The JSON-RPC method name.
	/// * `Params` - The JSON parameter value.
	///
	/// # Returns
	///
	/// The result `Value` on success, or an error `String`.
	pub async fn invoke(
		&self,

		Method: &str,

		Params: Value,
	) -> Result<Value, String> {
		if self.Closed.load(Ordering::Relaxed) {
			tracing::warn!(target:"Mist::WebSocket", "invoke({}) rejected: connection already closed", Method);

			return Err(Error::WebSocketErrorEnum::ConnectionClosed.to_string());
		}

		let Identifier = self.NextIdentifier.fetch_add(1, Ordering::Relaxed);

		let (Tx, Rx) = oneshot::channel();

		let _ = self.Pending.insert(Identifier, Tx);

		match self
			.Sink
			.lock()
			.await
			.send(Message::Text(Utf8Bytes::from(serde_json::json!({ "id": Identifier, "method": Method, "params": Params }).to_string())))
			.await {
			Err(Error) => {
				// Defensive: drop the sender inserted above so the reader's
				// reply path or the disconnect drain cannot settle this request
				// a second time after the send failure.

				if self.Pending.remove(&Identifier).is_none() {
					tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) send failed but pending entry was already removed", Method, Identifier);
				}

				tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) send failed: {}", Method, Identifier, Error);

				return Err(Error::WebSocketErrorEnum::SendFailed.to_string());
			},

			Ok(_) => {},
		}

		// Per-request deadline. `tokio::time::timeout` owns `Rx`; its future
		// is dropped on every exit below, which cancels the timer:
		//   - reply                 -> Rx ready, timeout returns, timer
		//     dropped;
		//   - disconnect drain/close -> reader sends `Err("connection closed")`
		//     into Rx, same drop path;
		//   - send failure          -> returned above, before a timer exists;
		//   - cancellation          -> Rx resolves Err, timer dropped;
		//   - deadline              -> elapsed, pending removed, timer dropped.
		// No timer outlives a settled request; the wire format is unchanged
		// because the deadline is local to this future.
		let Deadline = Timeout::Fn();

		match tokio::time::timeout(Deadline, Rx).await {
			Ok(Ok(Result)) => Result,

			Ok(Err(_)) => {
				// The response sender was dropped without a value. Remove any
				// lingering entry under the reader's lock and warn; never
				// report a cancelled channel as a successful reply.

				if self.Pending.remove(&Identifier).is_none() {
					tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) cancelled but pending entry was already removed", Method, Identifier);
				}

				tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) request cancelled: response channel closed", Method, Identifier);

				Err(Error::WebSocketErrorEnum::Cancelled.to_string())
			},

			Err(_) => {
				// The peer stayed connected and produced no reply. Remove the
				// pending sender under the same lock the reader uses so a late
				// reply or the drain cannot double-settle; dropping the sender
				// closes the channel, so a late send fails and is warned about
				// by the reader instead of yielding a false success.

				if self.Pending.remove(&Identifier).is_none() {
					tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) timed out but pending entry was already removed (settled concurrently)", Method, Identifier);
				}

				let Error = Error::WebSocketErrorEnum::Timeout {
					Identifier,

					Method: Method.to_string(),

					Millis: Deadline.as_millis() as u64,
				};

				tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) {}", Method, Identifier, Error);

				Err(Error.to_string())
			},
		}
	}
}

use std::sync::atomic::Ordering;

use futures_util::SinkExt;
use serde_json::Value;
use tokio::sync::oneshot;
use tokio_tungstenite::tungstenite::{Message, Utf8Bytes};

use super::{
	super::{Error, Timeout},
	WebSocketClient,
};
