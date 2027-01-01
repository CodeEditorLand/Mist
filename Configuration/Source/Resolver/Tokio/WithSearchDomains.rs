//! # Tokio::WithSearchDomains: configure search suffix expansion
//!
//! ## Contract
//!
//! - `WithSearchDomains(<Domains>) -> Struct`: replaces the resolver's search
//!   suffix list and returns the resolver for chaining.
//! - `Search::Fn` tries the suffixes in order for relative names; an empty list
//!   keeps the original literal-only behaviour.
//!
//! ## Limits
//!
//! - The suffixes are supplied by the caller; no system resolver configuration
//!   (`resolv.conf`, registry search list) is read.

impl ResolverTokio {

	/// Replaces the search domains tried for relative names.
	pub fn WithSearchDomains(mut self, Domains:Vec<String>) -> Self {
		self.Search = Domains;

		self
	}
}

use super::ResolverTokio;
