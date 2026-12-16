//! # WebSocket::Secret: the per-spawn shared secret
//!
//! ## What this is
//!
//! A cryptographically random 32-byte value that authenticates a WebSocket
//! upgrade. It is exchanged out of band - an environment variable from Mountain
//! to Cocoon, a Tauri invoke from Mountain to Sky - and presented on the
//! upgrade as a header, a query parameter or a subprotocol entry.
//!
//! ## What it refuses
//!
//! - A short secret: `from_hex` rejects anything that is not exactly 32 bytes.

use anyhow::Result;

#[derive(Clone)]
pub struct Struct(pub [u8; 32]);

impl Struct {
	/// Fills the secret from the thread-local RNG.
	pub fn random() -> Self { Self(rand::random::<[u8; 32]>()) }

	/// The secret as 64 lowercase hex characters.
	pub fn as_hex(&self) -> String { hex::encode(self.0) }

	/// Parses 64 hex characters back into a secret; any other length is an
	/// error rather than a truncated key.
	pub fn from_hex(Hex:&str) -> Result<Self> {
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
