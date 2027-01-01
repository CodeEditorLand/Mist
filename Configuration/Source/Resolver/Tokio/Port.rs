//! # Tokio::Port: read the resolver's server port
//!
//! ## Contract
//!
//! - `Port(&self) -> u16`: returns the loopback DNS server port this resolver
//!   queries over UDP and TCP.
//!
//! ## Limits
//!
//! - Returns the stored port only; it does not verify the server is listening.

impl ResolverTokio {

	/// Returns the loopback DNS server port this resolver queries.
	pub fn Port(&self) -> u16 { self.Port }
}

use super::ResolverTokio;
