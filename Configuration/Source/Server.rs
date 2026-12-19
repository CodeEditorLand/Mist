//! # Mist::Server: the loopback DNS server
//!
//! ## Contract
//!
//! - Declares `Blocking`, `Build` and `Serve`.
//! - `MUST` bind only loopback: every socket is checked before it accepts a
//!   query (mechanism: `Server::Serve::Fn` `match` on `IpAddr::is_loopback` and
//!   `M!(Guard(..))` returning `Err`).
//! - `MUST NOT` forward: `Server::Build::Fn` upserts one `editor.land.`
//!   handler, so a name with no zone handler is `REFUSED` by `Catalog::lookup`
//!   (mechanism: `Catalog`).
//!
//! ## Limits
//!
//! - Schema index: this file declares its child modules and holds no definition
//!   of its own; `Test` is a `#[cfg(test)]` module.
//! - Nothing at this level: `Build` owns the catalog, `Serve` owns the sockets
//!   and `Blocking` owns the synchronous wrapper.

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
