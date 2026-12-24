//! # Mist::Test: the DNS startup tests
//!
//! ## Contract
//!
//! - `#[cfg(test)]` module with one test per leaf: `EnabledValueParsing`
//!   (`Function::Enabled_Value::Fn`), `DnsPortLifecycle` (the port lifecycle:
//!   `Function::Start::Fn` with `MistDNS=Enabled` sets
//!   `Function::Port::Fn`, a second start is `Err`), `BuildCatalogApi`
//!   (`Server::Build::Fn`), `BuildZoneApi` (`Zone::Record::Fn`),
//!   `DeliverStartupReportWithoutReceiver`
//!   (`Function::DeliverStartupReport::Fn` with a dropped receiver) and
//!   `CustomZoneRefusesRecordsOutsideTheOrigin` (`Zone::Custom::Fn` record
//!   boundary: a record outside the origin and a SOA below the apex are
//!   refused).
//! - `MUST NOT` ship: behind `#[cfg(test)]` (mechanism: `cfg`).
//! - `MUST` keep the three `DNSPort` assertions in one test: the cell is
//!   process-wide and tests run concurrently (mechanism: single
//!   `DnsPortLifecycle::Fn`).
//!
//! ## Limits
//!
//! - No socket is bound or queried here beyond `Start::Fn`; the catalog and
//!   zone tests only check that the builders succeed, and the custom-zone test
//!   checks the origin and apex-SOA refusals without querying a handler.

mod BuildCatalogApi;

mod BuildZoneApi;

mod CustomZoneRefusesRecordsOutsideTheOrigin;

mod DeliverStartupReportWithoutReceiver;

mod DnsPortLifecycle;

mod EnabledValueParsing;
