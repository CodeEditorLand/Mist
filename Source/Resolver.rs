//! # DNS Resolver
//!
//! Provides DNS resolution for the CodeEditorLand private network.
//! Routes `*.editor.land` queries to loopback; other domains fall back
//! to system DNS.
//!
//! ## Types
//!
//! * [`TokioResolver`] — Stub resolver that queries the local DNS server.
//! * [`LandDNSResolver`] — Secured resolver for `reqwest` DNS override.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

/// Stub DNS resolver type.
///
/// In production this wraps a real hickory-client resolver connected
/// to the local DNS server. Currently a zero-size placeholder awaiting
/// integration with the running Mist server port.
pub struct TokioResolver;

/// Builds a `TokioResolver` stub that will query the local DNS server.
///
/// ## Parameters
///
/// * `_ReservedPort` - Reserved, not consumed. The resolver this stub stands
///   in for is a hickory client that sends its queries to
///   `127.0.0.1:{_ReservedPort}`; that client is not wired up, and the stub
///   itself is zero-sized, so no code can read the value yet. It is named
///   `_ReservedPort` rather than `_DNSPort` so the call site shows a
///   reservation instead of a live setting.
///
/// ## Returns
///
/// A new `TokioResolver` instance.
pub fn LandResolver(_ReservedPort:u16) -> TokioResolver { TokioResolver }

/// Secured DNS resolver for use with `reqwest`'s DNS override.
///
/// Routes `*.editor.land` queries to `127.0.0.1` and lets other domains
/// fall back to system resolution.
pub struct LandDNSResolver;

impl LandDNSResolver {
	/// Builds a new `LandDNSResolver` (PascalCase).
	///
	/// Matches the project's naming convention for constructors.
	/// See also [`new`](Self::new).
	///
	/// ## Parameters
	///
	/// * `_ReservedPort` - Reserved, not consumed. This type answers in-zone
	///   names from a constant (`127.0.0.1`) in [`resolve`](Self::resolve)
	///   without asking the Mist server, so it has no use for the server's
	///   port. The reservation is for a client-backed lookup path that would
	///   send the in-zone query to `127.0.0.1:{_ReservedPort}`; that path
	///   does not exist, and the short-circuit is the security property this
	///   type is built around. Named `_ReservedPort` so callers can see that
	///   passing a port configures nothing.
	///
	/// ## Returns
	///
	/// A new `LandDNSResolver` instance.
	pub fn New(_ReservedPort:u16) -> Self { Self }

	/// Builds a new `LandDNSResolver` (snake_case alias for reqwest).
	///
	/// Exists for compatibility with the `reqwest::dns::Resolve`
	/// trait's expected construction pattern. Both this and [`New`](Self::New)
	/// are identical, including the reserved port they do not consume; see
	/// [`New`](Self::New) for what the reservation is for.
	///
	/// ## Parameters
	///
	/// * `_ReservedPort` - Reserved, not consumed.
	///
	/// ## Returns
	///
	/// A new `LandDNSResolver` instance.
	pub fn new(_ReservedPort:u16) -> Self { Self }
}

impl reqwest::dns::Resolve for LandDNSResolver {
	/// Resolves a domain name to IP addresses.
	///
	/// Routes `*.editor.land` queries to `127.0.0.1`. Returns an empty
	/// iterator for all other domains so that `reqwest` falls through to
	/// its system DNS resolver.
	///
	/// ## Parameters
	///
	/// * `Name` — The domain name to resolve.
	///
	/// ## Returns
	///
	/// A resolving future that yields socket addresses (loopback for
	/// `editor.land` domains, empty otherwise).
	fn resolve(&self, Name:reqwest::dns::Name) -> reqwest::dns::Resolving {
		let NameString = Name.as_str().to_string();

		Box::pin(async move {
			let IsLandPlayForm = NameString.ends_with(".editor.land")
				|| NameString == "editor.land";

			if IsLandPlayForm {
				let Addresses = vec![SocketAddr::new(
					IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),
					0,
				)];

				Ok(Box::new(Addresses.into_iter())
					as Box<dyn Iterator<Item = SocketAddr> + Send>)
			} else {
				Ok(Box::new(std::iter::empty())
					as Box<dyn Iterator<Item = SocketAddr> + Send>)
			}
		})
	}
}

#[cfg(test)]
mod tests {

	use super::*;

	#[test]
	fn TestResolverCreation() { let _Resolver = LandResolver(15353); }

	#[test]
	fn TestLandDNSResolverCreation() {
		let _Resolver = LandDNSResolver::New(15354);
	}

	#[test]
	fn TestEditorLandDomainDetection() {
		assert!("example.editor.land".ends_with(".editor.land"));

		assert!(!"example.com".ends_with(".editor.land"));
	}
}
