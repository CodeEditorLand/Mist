//! # Mist::Resolver: DNS resolution for the private network
//!
//! ## Contract
//!
//! - Declares `Land`, `Loopback` and `Tokio`.
//! - `Loopback::Struct` answers `*.editor.land` with `127.0.0.1` and yields no
//!   address for any other name, so `reqwest` falls through to system
//!   resolution (mechanism: `match` in `Resolve::resolve`).
//! - `MUST NOT` resolve a name outside the zone here: the out-of-zone arm
//!   returns an empty iterator (mechanism: `match`).
//! - `Tokio::Struct` (built by `Land::Fn`) queries Mist's own DNS server on
//!   `127.0.0.1:<Port>` over UDP with `hickory-proto` messages and implements
//!   `reqwest::dns::Resolve` (mechanism: `ResolveName` + `UdpSocket`).
//!
//! ## Limits
//!
//! - `Tokio::Struct` performs A-record UDP queries only; it does not validate
//!   DNSSEC or retry over TCP.
//! - Schema index: this file declares its child modules and holds no definition
//!   of its own; `Test` is a `#[cfg(test)]` module.

pub mod Land;

pub mod Loopback;

pub mod Tokio;

#[cfg(test)]
mod Test {
	use std::net::{IpAddr, Ipv4Addr, SocketAddr};

	use reqwest::dns::Resolve;

	use super::{Land, Loopback};

	#[test]
	fn TestResolverCreation() {
		let Resolver = Land::Fn(15353);

		assert_eq!(Resolver.Port(), 15353);
	}

	#[tokio::test]
	async fn TestLandDNSResolverCreation() {
		let Resolver = Loopback::Struct::New(15354);

		let InZone:reqwest::dns::Name = "www.editor.land".parse().unwrap();

		let Addresses:Vec<_> =
			Resolve::resolve(&Resolver, InZone).await.unwrap().collect();

		assert_eq!(
			Addresses,

			vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0)]
		);

		let Apex:reqwest::dns::Name = "editor.land".parse().unwrap();

		assert_eq!(Resolve::resolve(&Resolver, Apex).await.unwrap().count(), 1);

		let Outside:reqwest::dns::Name = "example.com".parse().unwrap();

		assert_eq!(
			Resolve::resolve(&Resolver, Outside).await.unwrap().count(),

			0
		);
	}

	#[test]
	fn TestEditorLandDomainDetection() {
		assert!("example.editor.land".ends_with(".editor.land"));

		assert!(!"example.com".ends_with(".editor.land"));
	}
}
