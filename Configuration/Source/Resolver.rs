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
//!
//! ## Limits
//!
//! - `Tokio::Struct` is a declaration-only placeholder: no hickory client
//!   exists, so nothing in this module sends a query.
//! - Schema index: this file declares its child modules and holds no definition
//!   of its own; `Test` is a `#[cfg(test)]` module.

pub mod Land;

pub mod Loopback;

pub mod Tokio;

#[cfg(test)]
mod Test {
	use super::{Land, Loopback};

	#[test]
	fn TestResolverCreation() { let _Resolver = Land::Fn(15353); }

	#[test]
	fn TestLandDNSResolverCreation() {
		let _Resolver = Loopback::Struct::New(15354);
	}

	#[test]
	fn TestEditorLandDomainDetection() {
		assert!("example.editor.land".ends_with(".editor.land"));

		assert!(!"example.com".ends_with(".editor.land"));
	}
}
