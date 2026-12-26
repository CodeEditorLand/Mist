//! # Tokio::New: build the loopback DNS client resolver
//!
//! ## Contract
//!
//! - `New(<Port>) -> Struct`: stores the port of Mist's own DNS server on
//!   `127.0.0.1`.
//!
//! ## Limits
//!
//! - Construction only stores the port; no query is sent.

impl Struct {

	/// Builds a resolver for the loopback DNS server on `Port`.
	pub fn New(Port:u16) -> Self { Self { Port } }
}

use super::Struct;
