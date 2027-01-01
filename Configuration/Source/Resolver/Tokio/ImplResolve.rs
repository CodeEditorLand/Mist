//! # Tokio::ImplResolve: `reqwest::dns::Resolve` over the loopback resolver
//!
//! ## Contract
//!
//! - `resolve(<Name>) -> Resolving`: adapts `ResolveName`; a `NoError` reply
//!   (or a live cache entry) yields its addresses, an `NXDomain`/`Refused`
//!   reply or a name with no addresses yields an empty iterator, and any error
//!   is returned as a boxed error.
//!
//! ## Limits
//!
//! - Inherits `ResolveName`'s loopback-only UDP/TCP transport, CNAME following,
//!   TTL cache and fixed per-attempt timeouts; no DNSSEC validation is
//!   performed.

impl reqwest::dns::Resolve for ResolverTokio {
	/// Resolves `Name` through the loopback DNS server.
	fn resolve(&self, Name: reqwest::dns::Name) -> reqwest::dns::Resolving {
		let NameString = Name.as_str().to_string();

		let Resolver = self.clone();

		Box::pin(async move {
			match Resolver.ResolveName(&NameString).await {
				Ok(Addresses) => {
					Ok(Box::new(Addresses.into_iter())
						as Box<dyn Iterator<Item = SocketAddr> + Send>)
				},

				Err(Error) => Err(format!("{Error:#}").into()),
			}
		})
	}
}

use std::net::SocketAddr;

use super::ResolverTokio;
