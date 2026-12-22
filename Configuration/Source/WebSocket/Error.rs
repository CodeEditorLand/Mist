//! # WebSocket::Error: typed invoke failures
//!
//! ## Contract
//!
//! - `Enum`: the failures `invoke` can report: `Timeout { Method, Identifier,
//!   Millis }`, `Cancelled`, `ConnectionClosed` and `SendFailed`.
//! - `Display`: each variant owns its message; `Timeout` names the method, the
//!   identifier and the elapsed millis (mechanism: `match`).
//! - `MUST NOT` report a timeout silently: the variant carries the method, the
//!   identifier and the deadline that elapsed (mechanism: type).
//!
//! ## Limits
//!
//! - `invoke` keeps its `Result<Value, String>` signature for transport
//!   compatibility, so the typed variant is flattened to its `Display` text at
//!   that boundary.

/// Typed failures that `invoke` can report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {

	/// Peer stayed connected but produced no reply before the deadline.
	Timeout {
		/// The JSON-RPC method that timed out.
		Method:String,

		/// The request identifier that timed out.
		Identifier:u64,

		/// The deadline that elapsed, in milliseconds.
		Millis:u64,
	},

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
