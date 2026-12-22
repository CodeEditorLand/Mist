//! # Mist::Test::Integration: DNS server integration tests
//!
//! ## Contract
//!
//! - Tests the library API: `Mist::start` startup and port range,
//!   `Server::Build::Fn`, `Server::Serve::Fn` loopback binding,
//!   `Zone::Record::Fn`, `Zone::Authority::Fn`, `Zone::Custom::Fn`, the
//!   loopback and Tokio resolvers and the catalog zone boundary.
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
//! - `MUST` prove real loopback resolution: `test_dns_server_startup` queries
//!   the started server through `Resolver::Land::Fn`; the binding and resolver
//!   tests spawn a loopback server on an ephemeral port and assert a UDP query
//!   answers with a loopback address (mechanism: `ResolveName` + `assert!`).
//!
//! ## Limits
//!
//! - `start` is called in one test because `DNSPort` is process-wide; the
//!   remaining live-server tests bind their own loopback server on an ephemeral
//!   port. No DNSSEC behaviour is asserted.
//! - Queries are A-record UDP only; the tests do not assert TCP DNS framing.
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

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr},
	time::Duration,
};

use Mist::{Port, Resolver, Server, Zone};
use hickory_proto::rr::{LowerName, Name, RData};
use hickory_server::zone_handler::ZoneHandler;

/// Finds a loopback port free for both UDP and TCP.
fn free_loopback_port() -> u16 {
	for _ in 0..64 {
		let UDP = std::net::UdpSocket::bind(("127.0.0.1", 0))
			.expect("Failed to reserve a loopback UDP port");

		let Port = UDP.local_addr().expect("UDP local address").port();

		if let Ok(TCP) = std::net::TcpListener::bind(("127.0.0.1", Port)) {
			drop(TCP);

			drop(UDP);

			return Port;
		}
	}

	panic!("Could not find a loopback port free for UDP and TCP");
}

/// Spawns `Server::Serve::Fn` on a fresh loopback port and waits until both
/// sockets accept connections.
async fn spawn_loopback_server()
-> (u16, tokio::task::JoinHandle<anyhow::Result<()>>) {
	let Port = free_loopback_port();

	let Catalog = Server::Build::Fn().expect("Failed to build catalog");

	let Handle =
		tokio::spawn(async move { Server::Serve::Fn(Catalog, Port).await });

	let mut Ready = false;

	for _ in 0..100 {
		if Handle.is_finished() {
			let Result = Handle.await;

			panic!("loopback server ended before becoming ready: {Result:?}");
		}

		if tokio::net::TcpStream::connect(("127.0.0.1", Port)).await.is_ok() {
			Ready = true;

			break;
		}

		tokio::time::sleep(Duration::from_millis(20)).await;
	}

	if !Ready {
		Handle.abort();

		panic!("loopback server did not become ready on port {Port}");
	}

	(Port, Handle)
}

/// Test DNS server startup
#[tokio::test]
async fn test_dns_server_startup() {
	// The server refuses to start unless MistDNS enables it.
	unsafe {
		std::env::set_var("MistDNS", "Enabled");
	}

	// Start DNS server, preferring port 15353
	let port = Mist::start(15353).expect("Failed to start DNS server");

	// Port is only set once start has bound the server
	assert_eq!(Port(), port);

	// Verify port is in valid range
	assert!(port >= 1024, "Port should be >= 1024");

	// Let the background server task run briefly
	tokio::time::sleep(Duration::from_millis(100)).await;

	// A real query through the loopback resolver proves the server is bound
	// on 127.0.0.1 and serving the editor.land zone.
	let resolver = Resolver::Land::Fn(port);

	let addresses = resolver
		.ResolveName("www.editor.land")
		.await
		.expect("www.editor.land should resolve through the started server");

	assert!(
		addresses.iter().any(|address| address.ip().is_loopback()),
		"www.editor.land must resolve to a loopback address, got {addresses:?}"
	);

	let outside = resolver
		.ResolveName("example.com")
		.await
		.expect("out-of-zone query should yield an empty answer, not fail");

	assert!(
		outside.is_empty(),
		"example.com must not resolve through the editor.land server, got {outside:?}"
	);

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

/// Binds a real hickory server on a loopback ephemeral port and asserts that
/// both sockets are reachable on `127.0.0.1` and that a UDP DNS query is
/// answered with the zone's loopback A record.
#[tokio::test]
async fn test_dns_server_loopback_binding() {
	let (port, server) = spawn_loopback_server().await;

	// The TCP listener must be bound on loopback at the chosen port.
	let stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
		.await
		.expect("TCP listener should accept on 127.0.0.1");

	let peer = stream.peer_addr().expect("TCP peer address");

	assert!(
		peer.ip().is_loopback(),
		"TCP listener must be bound on loopback, got {peer}"
	);

	assert_eq!(peer.port(), port);

	// The UDP socket must answer a real DNS query on the same loopback port.
	let resolver = Resolver::Land::Fn(port);

	let addresses = resolver
		.ResolveName("www.editor.land")
		.await
		.expect("UDP query to loopback server should be answered");

	assert!(
		addresses.iter().any(|address| address.ip().is_loopback()),
		"www.editor.land must resolve to loopback, got {addresses:?}"
	);

	drop(stream);

	server.abort();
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

/// `Resolver::Land::Fn` builds a real loopback DNS client: a query to a live
/// server returns the zone's A record, an out-of-zone name returns no address,
/// and the `reqwest::dns::Resolve` adapter exposes the same answers.
#[tokio::test]
async fn test_resolver_queries_loopback_server() {
	use reqwest::dns::Resolve;

	let (port, server) = spawn_loopback_server().await;

	let resolver = Resolver::Land::Fn(port);

	assert_eq!(resolver.Port(), port);

	assert_eq!(
		resolver
			.ResolveName("www.editor.land")
			.await
			.expect("www.editor.land should resolve"),
		vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0)],
		"www.editor.land must resolve to 127.0.0.1 from the live server"
	);

	let outside = resolver
		.ResolveName("example.com")
		.await
		.expect("out-of-zone query should yield an empty answer");

	assert!(
		outside.is_empty(),
		"example.com must not resolve, got {outside:?}"
	);

	let trait_addresses:Vec<_> = Resolve::resolve(&resolver, {
		let Eliminated:reqwest::dns::Name =
			"sidecar.editor.land".parse().unwrap();
		Eliminated
	})
	.await
	.expect("reqwest Resolve adapter should succeed")
	.collect();

	assert!(
		trait_addresses.iter().any(|address| address.ip().is_loopback()),
		"sidecar.editor.land must resolve to loopback through reqwest \
		 adapter, got {trait_addresses:?}"
	);

	let outside_addresses:Vec<_> = Resolve::resolve(&resolver, {
		let Eliminated:reqwest::dns::Name = "example.com".parse().unwrap();
		Eliminated
	})
	.await
	.expect("reqwest Resolve adapter should succeed for refused names")
	.collect();

	assert!(
		outside_addresses.is_empty(),
		"reqwest adapter must yield no address for example.com, got \
		 {outside_addresses:?}"
	);

	server.abort();
}

/// `Resolver::Loopback::Struct` is the in-zone short-circuit: it answers
/// `editor.land` and `*.editor.land` with `127.0.0.1:0` and yields no address
/// for every other name, including lookalikes.
#[tokio::test]
async fn test_loopback_resolver_answers_editor_land_only() {
	use reqwest::dns::Resolve;

	let resolver = Resolver::Loopback::Struct::New(15401);

	for in_zone in ["editor.land", "www.editor.land", "sidecar.editor.land"] {
		let addresses:Vec<_> = Resolve::resolve(&resolver, {
			let Eliminated:reqwest::dns::Name = in_zone.parse().unwrap();
			Eliminated
		})
		.await
		.expect("in-zone resolution should succeed")
		.collect();

		assert_eq!(
			addresses,
			vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0)],
			"{in_zone} must resolve to 127.0.0.1:0"
		);
	}

	for outside in ["example.com", "editor.land.example.com", "noteditor.land"]
	{
		let addresses:Vec<_> = Resolve::resolve(&resolver, {
			let Eliminated:reqwest::dns::Name = outside.parse().unwrap();
			Eliminated
		})
		.await
		.expect("out-of-zone resolution should succeed with no address")
		.collect();

		assert!(
			addresses.is_empty(),
			"{outside} must yield no address, got {addresses:?}"
		);
	}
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
		assert!(
			catalog
				.find(&LowerName::from(Name::from_ascii(allowed).unwrap()))
				.is_some(),
			"{allowed} must be served by the editor.land zone"
		);
	}

	for refused in [
		"example.com.",
		"update.example.com.",
		"editor.land.example.com.",
		"noteditor.land.",
	] {
		assert!(
			catalog
				.find(&LowerName::from(Name::from_ascii(refused).unwrap()))
				.is_none(),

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

	let _ = (
		catalog1,

		Server::Build::Fn().expect("Failed to build second catalog"),
	);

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

	let records = match handler
		.lookup(&name, RecordType::A, None, LookupOptions::default())
		.await
	{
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

	let records = match authority
		.lookup(&name, RecordType::A, None, LookupOptions::default())
		.await
	{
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
