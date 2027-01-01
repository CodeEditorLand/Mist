//! # Tokio::ResolveName: resolve a name to socket addresses
//!
//! ## Contract
//!
//! - `ResolveName(<NameText>) -> Result<Vec<SocketAddr>>`: first checks the
//!   configured hosts table (`Hosts::Lookup::Fn`) for an exact name and returns
//!   its addresses with port `0` without any query; otherwise expands
//!   `<NameText>` with `Search::Fn` (literal-only when no search domains are
//!   configured) and returns the first candidate's non-empty answer from
//!   `ResolveCandidate`.
//! - A candidate with `NXDomain`/`Refused` or no addresses yields an empty list
//!   so the next search candidate can be tried; if every candidate is empty the
//!   result is an empty list. Transport, protocol and CNAME-bound failures are
//!   `Err`.
//!
//! ## Limits
//!
//! - No system resolver fallback and no DNSSEC validation; an empty or
//!   whitespace-only name yields an empty list. Search expansion and hosts
//!   overrides are opt-in (`WithSearchDomains` / `WithHosts`).

impl ResolverTokio {

	/// Resolves `NameText` through the configured hosts entries, search
	/// domains and the loopback DNS server, returning addresses with port `0`.
	///
	/// # Errors
	///
	/// Returns `Err` when the name cannot be encoded, when the loopback
	/// server times out over UDP and TCP, when a reply is malformed or
	/// mismatched, when a CNAME chain loops or exceeds its bound, or when the
	/// server returns a response code other than `NoError`, `NXDomain` or
	/// `Refused`.
	pub async fn ResolveName(&self, NameText:&str) -> Result<Vec<SocketAddr>> {
		if let Some(Addresses) = Hosts::Lookup::Fn(&self.Hosts, NameText) {
			return Ok(Addresses);
		}

		for Candidate in Search::Fn(NameText, &self.Search) {
			let Addresses = self.ResolveCandidate(&Candidate).await?;

			if !Addresses.is_empty() {
				return Ok(Addresses);
			}
		}

		Ok(Vec::new())
	}
}

use std::net::SocketAddr;

use anyhow::Result;

use super::{Hosts, Search, ResolverTokio};
