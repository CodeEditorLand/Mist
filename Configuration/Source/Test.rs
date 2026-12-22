//! # Mist::Test: the DNS startup tests
//!
//! ## Contract
//!
//! - `#[cfg(test)]` module with six tests: the port lifecycle (`start` with
//!   `MistDNS=Enabled` sets `Port`, a second `start` is `Err`),
//!   `Server::Build::Fn`, `Zone::Record::Fn`, `DeliverStartupReport` with a
//!   dropped receiver, the `Zone::Custom::Fn` record boundary (a record outside
//!   the origin and a SOA below the apex are refused), and `Enabled_Value`
//!   parsing.
//! - `MUST NOT` ship: behind `#[cfg(test)]` (mechanism: `cfg`).
//! - `MUST` keep the three `DNSPort` assertions in one test: the cell is
//!   process-wide and tests run concurrently (mechanism: single
//!   `test_dns_port_lifecycle`).
//!
//! ## Limits
//!
//! - No socket is bound or queried here beyond `start`; the catalog and zone
//!   tests only check that the builders succeed, and the custom-zone test
//!   checks the origin and apex-SOA refusals without querying a handler.

use std::sync::mpsc;

use anyhow::Result;

use crate::{DeliverStartupReport, Enabled_Value, Port, Server, Zone, start};

use super::*;

#[test]
fn test_enabled_value_parsing() {

	for Value in ["Enabled", "enabled", "1", "true", "On", "on"] {
		assert!(Enabled_Value(Value), "{Value} must enable the DNS server");
	}

	for Value in ["", "Disabled", "disabled", "0", "false", "Off", "Mist"] {
		assert!(
			!Enabled_Value(Value),

			"{Value:?} must not enable the DNS server"
		);
	}
}

// The DNSPort OnceCell is process-wide. Keeping the three assertions
// that depend on its state in one test makes them independent of test
// execution order (Rust runs tests concurrently in one process).
#[test]
fn test_dns_port_lifecycle() {

	assert_eq!(Port(), 0, "DNS_PORT must start unset");

	// The server refuses to start unless MistDNS enables it.
	unsafe {
		std::env::set_var("MistDNS", "Enabled");
	}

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

// A zone handler must never install a record it cannot serve: a name outside
// the origin and a SOA below the apex are both refused before any insert.
#[test]
fn test_custom_zone_refuses_records_outside_the_origin() {

	use hickory_proto::rr::{
		Name,
		RData,
		Record,
		rdata::{A, SOA},
	};

	let Origin = Name::from_ascii("example.test.").expect("an origin");

	let Soa = |At:&str| {
		Record::from_rdata(
			Name::from_ascii(At).expect("a name"),

			60,

			RData::SOA(SOA::new(
				Name::from_ascii("ns1.example.test.").expect("a primary name"),

				Name::from_ascii("hostmaster.example.test.")
					.expect("a mailbox"),

				1,

				3600,

				600,

				86400,

				60,
			)),
		)
	};

	assert!(
		Zone::Custom::Fn(
			&Origin,

			vec![
				Soa("example.test."),

				Record::from_rdata(
					Name::from_ascii("host.other.test.")
						.expect("a foreign name"),

					60,

					RData::A(A::new(127, 0, 0, 1)),
				)
			]
		)
		.is_err(),

		"a record outside the origin must be refused"
	);

	assert!(
		Zone::Custom::Fn(&Origin, vec![Soa("sub.example.test.")]).is_err(),

		"a SOA below the apex must be refused"
	);

	assert!(
		Zone::Custom::Fn(&Origin, vec![Soa("example.test.")]).is_ok(),

		"an apex SOA alone is a valid zone"
	);
}
