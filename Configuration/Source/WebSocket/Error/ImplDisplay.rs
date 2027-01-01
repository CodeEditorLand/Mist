//! # Error::ImplDisplay: `Display` for the typed invoke failures
//!
//! ## Contract
//!
//! - Each variant owns its message; `Timeout` names the method, the identifier
//!   and the elapsed millis.
//!
//! ## Limits
//!
//! - The message is the flattened text `invoke` returns in its `Result<Value,
//!   String>` signature.

impl std::fmt::Display for WebSocketErrorEnum {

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

use super::WebSocketErrorEnum;
