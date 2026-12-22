//! # WebSocket::Secret: the per-spawn shared secret
//!
//! ## Contract
//!
//! - `Struct(pub [u8; 32])`: a 32-byte value that authenticates a WebSocket
//!   upgrade.
//! - `random() -> Struct`: fills the secret from the thread-local RNG; `AsHex()
//!   -> String`: 64 lowercase hex characters; `FromHex(<Hex>) ->
//!   Result<Struct>`: parses 64 hex characters back into a secret.
//! - `MUST` reject any other length: a decoded length other than 32 bytes is
//!   `Err` rather than a truncated key (mechanism: `Result` + `anyhow::bail!`).
//!
//! ## Limits
//!
//! - Randomness is whatever `rand::random` provides; this module does not
//!   choose or carry the out-of-band exchange that delivers the secret.
//! - The hex encoding is lowercase only; `FromHex` accepts any valid hex
//!   spelling of 64 characters.

use anyhow::Result;

/// 32-byte shared secret that authenticates a WebSocket upgrade.
#[derive(Clone)]
pub struct Struct(
	/// The raw 32 secret bytes.
	pub [u8; 32],
);

impl Struct {

	/// Fills the secret from the thread-local RNG.
	pub fn random() -> Self { Self(rand::random::<[u8; 32]>()) }

	/// The secret as 64 lowercase hex characters.
	pub fn AsHex(&self) -> String { hex::encode(self.0) }

	/// Parses 64 hex characters back into a secret; any other length is an
	/// error rather than a truncated key.
	pub fn FromHex(Hex:&str) -> Result<Self> {
		let Bytes = hex::decode(Hex)?;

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
