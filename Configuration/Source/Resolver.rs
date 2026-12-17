//! # Mist::Resolver: DNS resolution for the private network
//!
//! ## What this is
//!
//! Routes `*.editor.land` queries to loopback and lets every other name fall
//! through to system resolution. The in-zone short-circuit is the security
//! property; the tokio resolver is a placeholder for a client that does not
//! exist yet.
//!
//! ## What it refuses
//!
//! - A forwarder: no name outside the zone is resolved here.
//!
//! Schema index: `Resolver` declares its child modules.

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
