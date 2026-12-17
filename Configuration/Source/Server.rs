//! # Mist::Server: the loopback DNS server
//!
//! ## What this is
//!
//! Builds the catalog that holds the one `editor.land.` zone and serves it on
//! `127.0.0.1`, over UDP and TCP, so the private network's names resolve only
//! from this machine.
//!
//! ## What it refuses
//!
//! - A non-loopback bind: every socket is checked before it accepts a query.
//! - A forwarder: a name with no zone handler is `REFUSED`, never forwarded.
//!
//! Schema index: `Server` declares its child modules.

pub mod Blocking;

pub mod Build;

pub mod Serve;

#[cfg(test)]
mod Test {

	use std::net::{IpAddr, Ipv4Addr, SocketAddr};

	use super::Build;

	#[test]
	fn TestBuildCatalog() {
		let _Catalog = Build::Fn().expect("Failed to build catalog");
	}

	#[test]
	fn TestSocketAddressIsLoopback() {
		let Address:SocketAddr =
			SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 5353);

		assert!(Address.ip().is_loopback());
	}
}
