//! # Resolver::Loopback: the in-zone short-circuit
//!
//! ## Contract
//!
//! - `Struct` implements `reqwest::dns::Resolve`.
//! - `New(<ReservedPort>) -> Struct`: builds the resolver; the port is reserved
//!   and unused.
//! - `resolve(<Name>) -> Resolving`: returns `[127.0.0.1:0]` for `editor.land`
//!   or a name ending in `.editor.land`, and an empty iterator otherwise
//!   (mechanism: `match`).
//! - `MUST NOT` forward an out-of-zone name: that arm yields no address, so
//!   `reqwest` falls through to the system resolver (mechanism: `match`).
//!
//! ## Limits
//!
//! - The in-zone answer is the constant `127.0.0.1:0`: no server is consulted
//!   and the port plays no part in the result.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

/// Resolver that short-circuits `editor.land` names to loopback.
pub struct Struct;

impl Struct {

	/// Build the resolver. The port is reserved for a client-backed lookup path
	/// that does not exist; the in-zone answer is a constant.
	pub fn New(_ReservedPort:u16) -> Self { Self }
}

impl reqwest::dns::Resolve for Struct {

	/// Returns `127.0.0.1:0` for `editor.land` and names ending in
	/// `.editor.land`; yields no address for any other name.
	fn resolve(&self, Name:reqwest::dns::Name) -> reqwest::dns::Resolving {
		let NameString = Name.as_str().to_string();

		Box::pin(async move {
			match NameString.ends_with(".editor.land")

				|| NameString == "editor.land"
			{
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
