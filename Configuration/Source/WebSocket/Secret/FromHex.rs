//! # Secret::FromHex: parse the secret from hex
//!
//! ## Contract
//!
//! - `FromHex(<Hex>) -> Result<Struct>`: parses 64 hex characters back into a
//!   32-byte secret.
//! - `MUST` reject any other length: a decoded length other than 32 bytes is
//!   `Err` rather than a truncated key (mechanism: `Result` + `anyhow::bail!`).
//!
//! ## Limits
//!
//! - Accepts any valid hex spelling of 64 characters.

impl WebSocketSecret {

	/// Parses 64 hex characters back into a secret; any other length is an
	/// error rather than a truncated key.
	pub fn FromHex(Hex:&str) -> Result<Self> {
		let Bytes = Hosted::Hex::Decode::Strict::Fn(Hex)?;

		if Bytes.len() != 32 {
			anyhow::bail!(
				"shared secret must be 32 bytes (got {})",

				Bytes.len()
			);
		}

		let mut Out = [0u8; 32];

		Out.copy_from_slice(&Bytes);

		Ok(Self(Out))
	}
}

use anyhow::Result;

use super::WebSocketSecret;
