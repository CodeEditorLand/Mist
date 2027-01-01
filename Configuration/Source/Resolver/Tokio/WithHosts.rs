//! # Tokio::WithHosts: configure `/etc/hosts`-style overrides
//!
//! ## Contract
//!
//! - `WithHosts(<Text>) -> Struct`: parses `<Text>` with `Hosts::Parse::Fn` and
//!   replaces the resolver's hosts table, returning the resolver for chaining.
//! - A configured exact name is answered from the table before any search
//!   expansion or DNS query.
//!
//! ## Limits
//!
//! - The text is supplied by the caller; no system hosts file is read
//!   implicitly. Entries are matched by exact lower-cased hostname only.

impl ResolverTokio {

	/// Replaces the hosts entries checked before DNS.
	pub fn WithHosts(mut self, Content:&str) -> Self {
		self.Hosts = Arc::new(Hosts::Parse::Fn(Content));

		self
	}
}

use std::sync::Arc;

use super::{Hosts, ResolverTokio};
