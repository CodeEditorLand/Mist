//! # Secret::AsHex: encode the secret as hex
//!
//! ## Contract
//!
//! - `AsHex(&self) -> String`: 64 lowercase hex characters.
//!
//! ## Limits
//!
//! - Lowercase only; no prefix or grouping.

impl WebSocketSecret {

	/// The secret as 64 lowercase hex characters.
	pub fn AsHex(&self) -> String { Hosted::Hex::Fn(&self.0) }
}

use super::WebSocketSecret;
