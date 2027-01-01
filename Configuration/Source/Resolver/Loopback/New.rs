//! # Loopback::New: build the in-zone resolver
//!
//! ## Contract
//!
//! - `New(<ReservedPort>) -> Struct`: builds the resolver; the port is reserved
//!   and unused.
//!
//! ## Limits
//!
//! - Construction only stores nothing; the in-zone answer is a constant.

impl ResolverLoopback {
	/// Build the resolver. The port is reserved for a client-backed lookup path
	/// that does not exist; the in-zone answer is a constant.
	pub fn New(_ReservedPort: u16) -> Self { Self }
}

use super::ResolverLoopback;
