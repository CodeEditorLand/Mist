//! # Mist::Test::Integration: DNS server integration tests
//!
//! ## Contract
//!
//! - Tests the library API: `Function::Start::Fn` startup and port range,
//!   `Server::Build::Fn`, `Server::Serve::Fn` loopback binding,
//!   `Zone::Record::Fn`, `Zone::Authority::Fn`, `Zone::Custom::Fn`, the
//!   loopback and Tokio resolvers and the catalog zone boundary; each test is
//!   one leaf under `Test/Integration/` with `FreeLoopbackPort` and
//!   `SpawnLoopbackServer` as the shared helpers.
//! - `MUST` refuse every name outside `editor.land.` at the catalog:
//!   `Catalog::find` returns `Some` for in-zone names and `None` for
//!   `example.com.`, `update.example.com.`, `editor.land.example.com.` and
//!   `noteditor.land.` (mechanism: `assert!`).
//! - `MUST NOT` carry a forward allowlist claim: `NoForwardAllowlistClaim::Fn`
//!   asserts `ForwardSecurity.rs` contains `REFUSED` and neither
//!   `DefaultForwardAllowlist` nor an upstream-forwarding claim (mechanism:
//!   `include_str!` + `assert!`).
//! - The zone must serve its records: `www.editor.land.` resolves to a
//!   `127.x.x.x` A record and `Zone::Custom::Fn` serves the supplied `10.0.0.7`
//!   (mechanism: `assert!` on `lookup` results).
//! - `MUST` prove real loopback resolution: `DNSServerStartup::Fn` queries the
//!   started server through `Resolver::Land::Fn`; the binding and resolver
//!   tests spawn a loopback server on an ephemeral port and assert a UDP query
//!   answers with a loopback address (mechanism: `ResolveName` + `assert!`).
//!
//! ## Limits
//!
//! - `Function::Start::Fn` is called in one test because
//!   `Function::DNSPort::Const` is process-wide; the remaining live-server
//!   tests bind their own loopback server on an ephemeral port. No DNSSEC
//!   behaviour is asserted.
//! - The live tests assert the ordinary UDP `A` answer path; they do not force
//!   a truncated reply, assert the `AAAA`/typed-record paths or assert TCP DNS
//!   framing. Those pure protocol paths are covered by the unit tests under
//!   `Resolver::Tokio::Test`.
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

#[path = "Integration/AuthorityCreation.rs"]
mod AuthorityCreation;

#[path = "Integration/CustomAuthorityServesSuppliedRecords.rs"]
mod CustomAuthorityServesSuppliedRecords;

#[path = "Integration/DNSCatalogBuilding.rs"]
mod DNSCatalogBuilding;

#[path = "Integration/DNSServerLoopbackBinding.rs"]
mod DNSServerLoopbackBinding;

#[path = "Integration/DNSServerStartup.rs"]
mod DNSServerStartup;

#[path = "Integration/EditorLandZoneServesItsRecords.rs"]
mod EditorLandZoneServesItsRecords;

#[path = "Integration/FreeLoopbackPort.rs"]
mod FreeLoopbackPort;

#[path = "Integration/LoopbackResolution.rs"]
mod LoopbackResolution;

#[path = "Integration/LoopbackResolverAnswersEditorLandOnly.rs"]
mod LoopbackResolverAnswersEditorLandOnly;

#[path = "Integration/MultipleDNSServers.rs"]
mod MultipleDNSServers;

#[path = "Integration/NoForwardAllowlistClaim.rs"]
mod NoForwardAllowlistClaim;

#[path = "Integration/NonEditorLandNamesAreRefused.rs"]
mod NonEditorLandNamesAreRefused;

#[path = "Integration/ResolverQueriesLoopbackServer.rs"]
mod ResolverQueriesLoopbackServer;

#[path = "Integration/SpawnLoopbackServer.rs"]
mod SpawnLoopbackServer;

#[path = "Integration/ZoneCreation.rs"]
mod ZoneCreation;

#[path = "Integration/ZoneRecordTypes.rs"]
mod ZoneRecordTypes;
