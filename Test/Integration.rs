//! # Mist::Test::Integration: DNS server integration tests
//!
//! ## Contract
//!
//! - Tests the library API: `Mist::start` startup and port range,
//!   `Server::Build::Fn`, `Zone::Record::Fn`, `Zone::Authority::Fn`,
//!   `Zone::Custom::Fn`, the resolver stubs and the catalog zone boundary.
//! - `MUST` refuse every name outside `editor.land.` at the catalog:
//!   `Catalog::find` returns `Some` for in-zone names and `None` for
//!   `example.com.`, `update.example.com.`, `editor.land.example.com.` and
//!   `noteditor.land.` (mechanism: `assert!`).
//! - `MUST NOT` carry a forward allowlist claim:
//!   `test_no_forward_allowlist_claim` asserts `ForwardSecurity.rs` contains
//!   `REFUSED` and neither `DefaultForwardAllowlist` nor an upstream-forwarding
//!   claim (mechanism: `include_str!` + `assert!`).
//! - The zone must serve its records: `www.editor.land.` resolves to a
//!   `127.x.x.x` A record and `Zone::Custom::Fn` serves the supplied `10.0.0.7`
//!   (mechanism: `assert!` on `lookup` results).
//!
//! ## Limits
//!
//! - No DNS query is sent to a live server and no DNSSEC behaviour is asserted:
//!   `start` is called in one test, and the rest inspect catalogs and zones
//!   directly.
//! - The resolver tests are stubs: they check construction only, not `resolve`.
//! - Nothing at this level: an assertion failure fails the test.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::time::Duration;

use Mist::{Port, Resolver, Server, Zone};
use hickory_proto::rr::{LowerName, Name, RData};
use hickory_server::zone_handler::ZoneHandler;

/// Test DNS server startup
#[tokio::test]
async fn test_dns_server_startup() {
	// Start DNS server, preferring port 15353
	let port = Mist::start(15353).expect("Failed to start DNS server");

	// Port is only set once start has bound the server
	assert_eq!(Port(), port);

	// Verify port is in valid range
	assert!(port >= 1024, "Port should be >= 1024");

	// Let the background server task run briefly
	tokio::time::sleep(Duration::from_millis(100)).await;

	println!("DNS server started successfully on port {}", port);
}

/// Test DNS catalog building
#[test]
fn test_dns_catalog_building() {
	let catalog = Server::Build::Fn();

	assert!(catalog.is_ok(), "Should be able to build catalog");

	let _catalog = catalog.expect("Catalog should be created");

	println!("DNS catalog built successfully");
}

/// STUB / NO-OP - does not actually test loopback binding; it only
/// confirms `Server::Build::Fn` succeeds. A real test would start the
/// server and assert a UDP socket is bound on 127.0.0.1 and answers a
/// query. That cannot be asserted here yet: `start()` binds the
/// process-wide port once, so a second startup in the same test process
/// is refused.
#[test]
fn test_dns_server_loopback_binding_stub() {
	// Verify we can build a catalog
	let catalog = Server::Build::Fn().expect("Failed to build catalog");

	let _ = catalog;

	// The actual binding test would require starting the server in its
	// own process
	println!("Loopback binding test passed");
}

/// Test zone creation
#[test]
fn test_zone_creation() {
	let zone = Zone::Record::Fn();

	assert!(zone.is_ok(), "Should be able to create zone");

	let zone_records = zone.expect("Zone should be created");

	assert!(!zone_records.is_empty(), "Zone should contain records");

	println!("Zone created successfully with {} records", zone_records.len());
}

/// Test authority creation
#[test]
fn test_authority_creation() {
	let authority = Zone::Authority::Fn();

	assert!(authority.is_ok(), "Should be able to create authority");

	let _authority = authority.expect("Authority should be created");

	println!("Authority created successfully");
}

/// STUB - constructs the resolver but asserts no behaviour. A real test
/// would send a `*.editor.land` query through it and assert a loopback
/// answer; it cannot yet because `Resolver::Tokio::Struct` is a zero-size
/// placeholder awaiting a real DNS client.
#[test]
fn test_resolver_creation_stub() {
	let resolver = Resolver::Land::Fn(15400);

	// Just verify creation works - the resolver is a stub
	let _ = resolver;

	println!("Resolver created successfully");
}

/// STUB - constructs the resolver but asserts no behaviour. A real test
/// would call `resolve()` (via `reqwest::dns::Resolve`) and assert that an
/// `*.editor.land` name yields 127.0.0.1 and other names yield nothing;
/// this test only checks that construction does not panic.
#[test]
fn test_land_dns_resolver_creation_stub() {
	let resolver = Resolver::Loopback::Struct::New(15401);

	// Just verify creation works - the resolver is a stub
	let _ = resolver;

	println!("Land DNS resolver created successfully");
}

/// The zone boundary is the only forward policy Mist enforces: the catalog
/// holds exactly one handler, for `editor.land.`, so `Catalog::find` - the
/// decision point `Catalog::lookup` uses to answer or `REFUSED` - resolves
/// every name inside that zone and no name outside it.
///
/// The names below are chosen so that a substring test could not pass them:
/// `editor.land.example.com.` merely contains the zone name, and
/// `noteditor.land.` merely ends with the zone name.
#[test]
fn test_non_editor_land_names_are_refused() {
	let catalog = Server::Build::Fn().expect("Failed to build catalog");

	for allowed in ["editor.land.", "www.editor.land.", "sidecar.editor.land."]
	{
		let name = LowerName::from(Name::from_ascii(allowed).unwrap());

		assert!(
			catalog.find(&name).is_some(),
			"{allowed} must be served by the editor.land zone"
		);
	}

	for refused in [
		"example.com.",
		"update.example.com.",
		"editor.land.example.com.",
		"noteditor.land.",
	] {
		let name = LowerName::from(Name::from_ascii(refused).unwrap());

		assert!(
			catalog.find(&name).is_none(),
			"{refused} must have no zone handler and be REFUSED"
		);
	}
}

/// Guards against re-introducing an inert forward policy.
///
/// Mist has no forwarder: nothing queries an upstream resolver, so a list of
/// "domains that may be forwarded" would have no consumer and would silently
/// do nothing when edited. `ForwardSecurity.rs` must therefore document the
/// refusal it actually gets from the catalog, not an allowlist.
///
/// If forwarding is ever implemented, replace this test with one that drives
/// the real forwarder rather than deleting the guard.
#[test]
fn test_no_forward_allowlist_claim() {
	let source = include_str!("../Configuration/Source/ForwardSecurity.rs");

	assert!(
		!source.contains("DefaultForwardAllowlist"),
		"ForwardSecurity.rs must not expose a forward allowlist that nothing \
		 consumes"
	);

	assert!(
		!source.to_lowercase().contains("forward to upstream"),
		"ForwardSecurity.rs must not claim upstream forwarding, which Mist \
		 does not implement"
	);

	assert!(
		source.contains("REFUSED"),
		"ForwardSecurity.rs must document the refusal the catalog actually \
		 returns"
	);
}

/// Test multiple DNS server instances
#[test]
fn test_multiple_dns_servers() {
	// Two catalogs can be built independently; the port is bound by the
	// server, not by the catalog, so no port is varied here.
	let catalog1 = Server::Build::Fn().expect("Failed to build first catalog");

	let catalog2 = Server::Build::Fn().expect("Failed to build second catalog");

	let _ = (catalog1, catalog2);

	println!("Multiple DNS servers tested successfully");
}

/// Test zone record types
#[test]
fn test_zone_record_types() {
	let zone = Zone::Record::Fn().expect("Failed to create zone");

	// Check for SOA record
	let has_soa = zone.iter().any(|r| matches!(r.data, RData::SOA(_)));

	assert!(has_soa, "Zone should have SOA record");

	// Check for NS record
	let has_ns = zone.iter().any(|r| matches!(r.data, RData::NS(_)));

	assert!(has_ns, "Zone should have NS record");

	// Check for A records
	let has_a = zone.iter().any(|r| matches!(r.data, RData::A(_)));

	assert!(has_a, "Zone should have A records");

	println!("Zone record types verified successfully");
}

/// The catalog's handler must serve the records `Zone::Record::Fn` builds.
///
/// A handler built without its records answers every in-zone query with an
/// empty answer. This drives the same `Catalog::find` path the refusal test
/// uses, then asks the handler for a name the zone function defines and
/// requires a record back.
#[tokio::test]
async fn test_editor_land_zone_serves_its_records() {
	use hickory_proto::rr::RecordType;
	use hickory_server::zone_handler::{LookupControlFlow, LookupOptions};

	let catalog = Server::Build::Fn().expect("Failed to build catalog");

	let name = LowerName::from(Name::from_ascii("www.editor.land.").unwrap());

	let handlers =
		catalog.find(&name).expect("www.editor.land. must have a zone handler");

	let handler = handlers.first().expect("the zone must have a handler");

	let answer = handler
		.lookup(&name, RecordType::A, None, LookupOptions::default())
		.await;

	let records = match answer {
		LookupControlFlow::Continue(Ok(records)) => records,

		LookupControlFlow::Continue(Err(error)) => {
			panic!("lookup for www.editor.land. failed: {error}")
		},

		LookupControlFlow::Break(Err(error)) => {
			panic!("lookup for www.editor.land. failed: {error}")
		},

		LookupControlFlow::Break(Ok(_)) => {
			panic!("unexpected Break with an answer")
		},

		LookupControlFlow::Skip => {
			panic!("the editor.land zone skipped the query")
		},
	};

	assert!(
		!records.is_empty(),
		"www.editor.land. A must be served by the zone, got an empty answer"
	);

	let addresses:Vec<_> = records
		.iter()
		.filter_map(|record| {
			match record.data {
				RData::A(ip) => Some(ip.octets()),
				_ => None,
			}
		})
		.collect();

	assert!(
		!addresses.is_empty(),
		"the answer must contain an A record for www.editor.land."
	);

	for octets in addresses {
		assert_eq!(
			octets[0], 127,
			"www.editor.land. must resolve to a loopback address, got \
			 {}.{}.{}.{}",
			octets[0], octets[1], octets[2], octets[3]
		);
	}
}

/// `Zone::Custom::Fn` must serve the record set its caller supplies.
///
/// A handler that ignored its records parameter would return an empty
/// authority. This builds an unrelated origin (`example.test.`) and requires
/// the supplied name to answer.
#[tokio::test]
async fn test_custom_authority_serves_supplied_records() {
	use hickory_proto::rr::{
		Record,
		RecordType,
		rdata::{A, SOA},
	};
	use hickory_server::zone_handler::{LookupControlFlow, LookupOptions};

	let origin = Name::from_ascii("example.test.").unwrap();

	let supplied = vec![
		Record::from_rdata(
			origin.clone(),
			60,
			RData::SOA(SOA::new(
				Name::from_ascii("ns1.example.test.").unwrap(),
				Name::from_ascii("hostmaster.example.test.").unwrap(),
				1,
				3600,
				600,
				86400,
				60,
			)),
		),
		Record::from_rdata(
			Name::from_ascii("host.example.test.").unwrap(),
			60,
			RData::A(A::new(10, 0, 0, 7)),
		),
	];

	let authority = Zone::Custom::Fn(&origin, supplied)
		.expect("Failed to build custom authority");

	let name = LowerName::from(Name::from_ascii("host.example.test.").unwrap());

	let answer = authority
		.lookup(&name, RecordType::A, None, LookupOptions::default())
		.await;

	let records = match answer {
		LookupControlFlow::Continue(Ok(records)) => records,

		LookupControlFlow::Continue(Err(error)) => {
			panic!("lookup for host.example.test. failed: {error}")
		},

		LookupControlFlow::Break(Err(error)) => {
			panic!("lookup for host.example.test. failed: {error}")
		},

		LookupControlFlow::Break(Ok(_)) => {
			panic!("unexpected Break with an answer")
		},

		LookupControlFlow::Skip => panic!("the custom zone skipped the query"),
	};

	let addresses:Vec<_> = records
		.iter()
		.filter_map(|record| {
			match record.data {
				RData::A(ip) => Some(ip.octets()),
				_ => None,
			}
		})
		.collect();

	assert_eq!(
		addresses,
		vec![[10, 0, 0, 7]],
		"CustomAuthority must serve the A record its caller supplied"
	);
}

/// Test loopback resolution
#[test]
fn test_loopback_resolution() {
	let zone = Zone::Record::Fn().expect("Failed to create zone");

	// Check that all A records resolve to 127.x.x.x
	for record in &zone {
		match record.data {
			RData::A(ip) => {
				let octets = ip.octets();

				assert_eq!(
					octets[0], 127,
					"A record for {} should resolve to 127.x.x.x, got \
					 {}.{}.{}.{}",
					record.name, octets[0], octets[1], octets[2], octets[3]
				);
			},

			_ => {},
		}
	}

	println!("Loopback resolution verified successfully");
}
