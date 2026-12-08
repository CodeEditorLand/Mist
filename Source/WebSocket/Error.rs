//! # WebSocket::Error: typed invoke failures
//!
//! ## What this is
//!
//! The failures `WebSocket::Client::invoke` can report. `invoke` keeps its
//! `Result<Value, String>` signature for transport compatibility; each variant
//! owns the canonical message, so a timeout is a distinct typed error rather
//! than an ambiguous string.
//!
//! ## What it refuses
//!
//! - A silent timeout: the variant carries the method, the identifier and the
//!   deadline that elapsed, so the message names all three.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// Peer stayed connected but produced no reply before the deadline.
	Timeout { Method:String, Identifier:u64, Millis:u64 },

	/// The response oneshot was dropped without a value.
	Cancelled,

	/// The client was already closed when `invoke` was called.
	ConnectionClosed,

	/// The request frame could not be sent.
	SendFailed,
}

impl std::fmt::Display for Enum {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Timeout { Method, Identifier, Millis } => {
				write!(
					Formatter,
					"request timed out after {} ms: {}/{} (peer connected but \
					 silent)",
					Millis, Method, Identifier
				)
			},

			Self::Cancelled => Formatter.write_str("request cancelled"),

			Self::ConnectionClosed => Formatter.write_str("connection closed"),

			Self::SendFailed => Formatter.write_str("send failed"),
		}
	}
}

impl std::error::Error for Enum {}
