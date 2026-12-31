//! # WebSocket::Secret: the per-spawn shared secret
//!
//! ## Contract
//!
//! - `Struct(pub [u8; 32])`: a 32-byte value that authenticates a WebSocket
//!   upgrade; its methods live in child leaves (`random`, `AsHex`, `FromHex`).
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

#[path = "Secret/AsHex.rs"]
mod AsHex;

#[path = "Secret/FromHex.rs"]
mod FromHex;

#[path = "Secret/random.rs"]
mod random;

/// 32-byte shared secret that authenticates a WebSocket upgrade.
#[derive(Clone)]
pub struct WebSocketSecret(
	/// The raw 32 secret bytes.
	pub [u8; 32],
);
