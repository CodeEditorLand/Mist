//! # Server::Build: the catalog
//!
//! ## Contract
//!
//! - `Fn() -> Result<Catalog>`: builds a catalog holding one authoritative
//!   `editor.land.` handler from `Zone::Authority::Fn`.
//! - `MUST NOT` accept a port: a catalog maps zone names to handlers, and the
//!   records it serves are `127.0.0.1` addresses that carry none; the bind port
//!   belongs to `Server::Serve::Fn` and `start` (mechanism: the function takes
//!   no arguments).
//! - Refuses a zone handler that fails to build: `Err` from
//!   `Zone::Authority::Fn()?` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Forward policy is the single upsert: a name with no matching handler gets
//!   `REFUSED` from `Catalog::lookup`; no allowlist or upstream forwarder is
//!   configured here.
//!
//! Because: a port argument here would be ignored - a catalog maps zone names
//! to handlers and the bind port belongs to `Server::Serve::Fn` and `start` -
//! so a caller could believe it had configured the bind.

/// Builds the DNS catalog with one authoritative `editor.land.` zone handler.
///
/// # Errors
///
/// Returns `Err` when `Zone::Authority::Fn` fails to build the zone handler.
pub fn Fn() -> Result<Catalog> {

	let mut Catalog = Catalog::new();

	// The handler comes from `Zone::Authority::Fn`, which loads the SOA/NS/A
	// records `Zone::Record::Fn` builds. Building an `empty` handler here
	// instead would upsert an authority that answers every in-zone name with
	// NXDOMAIN.

	Catalog.upsert(
		hickory_proto::rr::LowerName::from(
			&hickory_proto::rr::Name::from_ascii("editor.land.").unwrap(),
		),

		vec![Arc::new(crate::Zone::Authority::Fn()?)],
	);

	Ok(Catalog)
}

use std::sync::Arc;

use anyhow::Result;

use hickory_server::zone_handler::Catalog;
