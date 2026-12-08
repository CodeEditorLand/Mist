//! # Mist::Tests: the DNS startup tests
//!
//! ## What this is
//!
//! Covers the DNS port lifecycle, building the catalog and the zone, and the
//! startup-report helper's behaviour when its receiver has gone.
//!
//! ## What it refuses
//!
//! - A test that ships: the module is behind `#[cfg(test)]`, so it compiles
//!   only under test and never enters the binary.

use std::sync::mpsc;

use anyhow::Result;

use crate::{DeliverStartupReport, Server, Zone, dns_port, start};
use super::*;

// The DNS_PORT OnceCell is process-wide. Keeping the three assertions
// that depend on its state in one test makes them independent of test
// execution order (Rust runs tests concurrently in one process).
#[test]
fn test_dns_port_lifecycle() {
	assert_eq!(dns_port(), 0, "DNS_PORT must start unset");

	// Use a non-standard port for testing.
	let preferred_port = 15353;

	let port = start(preferred_port).expect("Failed to start DNS server");

	assert!(port >= 1024, "Port should be >= 1024");

	assert!(port <= 65535, "Port should be <= 65535");

	assert_eq!(dns_port(), port, "DNS_PORT should match returned port");

	// The global is set exactly once; a second start must be rejected.
	assert!(start(15355).is_err(), "Second start should fail");
}

#[test]
fn test_build_catalog_api() {
	let catalog = Server::Build::Fn();

	assert!(catalog.is_ok(), "Should be able to build catalog");
}

// A vanished `start()` caller must not turn the report into a panic or a
// silent drop: the helper is the only thing between an undeliverable
// error and no signal at all.
#[test]
fn test_deliver_startup_report_without_receiver() {
	let (Sender, Receiver) = mpsc::channel::<Result<u16>>();

	drop(Receiver);

	DeliverStartupReport(
		&Sender,
		Err(anyhow::anyhow!("deliberate test failure")),
	);
}

#[test]
fn test_build_zone_api() {
	let zone = Zone::Record::Fn();

	assert!(zone.is_ok(), "Should be able to build zone");
}
