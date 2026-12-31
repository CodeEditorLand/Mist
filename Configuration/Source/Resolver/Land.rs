//! # Resolver::Land: build the loopback resolver
//!
//! ## Contract
//!
//! - `Fn(<ReservedPort>) -> Resolver::Tokio::Struct`: builds the in-zone
//!   resolver that queries Mist's own DNS server on `127.0.0.1:<Port>`.
//! - The port is carried into the returned `Tokio::Struct` and used for every
//!   UDP query and TCP fallback (mechanism: `Tokio::Struct::New`).
//!
//! ## Limits
//!
//! - No lookup happens in `Fn` itself: construction only stores the port; the
//!   caller performs lookups through `Tokio::Struct::ResolveName`,
//!   `Tokio::Struct::ResolveRecords` or `reqwest::dns::Resolve`. The returned
//!   resolver starts with an empty cache, no search domains and no hosts
//!   entries; `WithSearchDomains` and `WithHosts` opt in to those features.

/// Builds the loopback DNS resolver for the server listening on `ReservedPort`.
pub fn Fn(ReservedPort:u16) -> super::Tokio::ResolverTokio {
	super::Tokio::ResolverTokio::New(ReservedPort)
}
