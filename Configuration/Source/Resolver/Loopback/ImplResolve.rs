//! # Loopback::ImplResolve: `reqwest::dns::Resolve` for the loopback resolver
//!
//! ## Contract
//!
//! - `resolve(<Name>) -> Resolving`: returns `[127.0.0.1:0]` for `editor.land`
//!   and names ending in `.editor.land`, compared case-insensitively as DNS
//!   requires; yields no address for any other name.
//!
//! ## Limits
//!
//! - The in-zone answer is the constant `127.0.0.1:0`; no server is consulted.

impl reqwest::dns::Resolve for ResolverLoopback {

	/// Returns `127.0.0.1:0` for `editor.land` and names ending in
	/// `.editor.land`, compared case-insensitively; yields no address for any
	/// other name.
	fn resolve(&self, Name:reqwest::dns::Name) -> reqwest::dns::Resolving {
		let InZone = Hosted::Text::Ends_Ignore_ASCII_Case::Fn(
			Name.as_str(),

			".editor.land",
		) || Name.as_str().eq_ignore_ascii_case("editor.land");

		Box::pin(async move {
			match InZone {
				true => {
					Ok(Box::new(
						vec![SocketAddr::new(
							IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),

							0,
						)]
						.into_iter(),
					)
						as Box<dyn Iterator<Item = SocketAddr> + Send>)
				},

				false => {
					Ok(Box::new(std::iter::empty())
						as Box<dyn Iterator<Item = SocketAddr> + Send>)
				},
			}
		})
	}
}

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use super::ResolverLoopback;
