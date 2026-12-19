//! # Mist::Test: the DNS startup tests
//!
//! ## Contract
//!
//! - `#[cfg(test)]` module with four tests: the port lifecycle (`start` sets
//!   `Port`, a second `start` is `Err`), `Server::Build::Fn`,
//!   `Zone::Record::Fn`, and `DeliverStartupReport` with a dropped receiver.
//! - `MUST NOT` ship: behind `#[cfg(test)]` (mechanism: `cfg`).
//! - `MUST` keep the three `DNSPort` assertions in one test: the cell is
//!   process-wide and tests run concurrently (mechanism: single
//!   `test_dns_port_lifecycle`).
//!
//! ## Limits
//!
//! - No socket is bound or queried here beyond `start`; the catalog and zone
//!   tests only check that the builders succeed.

use std::sync::mpsc;

use anyhow::Result;

use crate::{DeliverStartupReport, Port, Server, Zone, start};
use super::*;

// The DNSPort OnceCell is process-wide. Keeping the three assertions
// that depend on its state in one test makes them independent of test
// execution order (Rust runs tests concurrently in one process).
#[test]
fn test_dns_port_lifecycle() {
	assert_eq!(Port(), 0, "DNS_PORT must start unset");

	// Use a non-standard port for testing.

	let port = start(15353).expect("Failed to start DNS server");

	assert!(port >= 1024, "Port should be >= 1024");

	assert_eq!(Port(), port, "DNS_PORT should match returned port");

	// The global is set exactly once; a second start must be rejected.
	assert!(start(15355).is_err(), "Second start should fail");
}

#[test]
fn test_build_catalog_api() {
	assert!(Server::Build::Fn().is_ok(), "Should be able to build catalog");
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
	assert!(Zone::Record::Fn().is_ok(), "Should be able to build zone");
}
