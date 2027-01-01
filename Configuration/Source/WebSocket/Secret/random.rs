//! # Secret::random: fill the secret from the thread-local RNG
//!
//! ## Contract
//!
//! - `random() -> Struct`: fills the 32-byte secret from `rand::random`.
//!
//! ## Limits
//!
//! - Randomness is whatever `rand::random` provides.

impl WebSocketSecret {

	/// Fills the secret from the thread-local RNG.
	pub fn random() -> Self { Self(rand::random::<[u8; 32]>()) }
}

use super::WebSocketSecret;
