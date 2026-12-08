//! # Resolver::Loopback: the in-zone short-circuit
//!
//! ## What this is
//!
//! A `reqwest` DNS resolver that answers every `*.editor.land` name with
//! `127.0.0.1` and yields nothing for any other name, so `reqwest` falls
//! through to the system resolver.
//!
//! ## What it refuses
//!
//! - A forwarded name: an out-of-zone query yields no address here.
//! - A second constructor name: `New` is the only one.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

pub struct Struct;

impl Struct {
	/// Build the resolver. The port is reserved for a client-backed lookup path
	/// that does not exist; the in-zone answer is a constant.
	pub fn New(_ReservedPort:u16) -> Self { Self }
}

impl reqwest::dns::Resolve for Struct {
	fn resolve(&self, Name:reqwest::dns::Name) -> reqwest::dns::Resolving {
		let NameString = Name.as_str().to_string();

		Box::pin(async move {
			let IsLand = NameString.ends_with(".editor.land")
				|| NameString == "editor.land";

			match IsLand {
				true => {
					let Addresses = vec![SocketAddr::new(
						IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),
						0,
					)];

					Ok(Box::new(Addresses.into_iter())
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
