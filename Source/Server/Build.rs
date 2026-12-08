//! # Server::Build: the catalog
//!
//! ## What this is
//!
//! Builds the DNS catalog for the private network: one authoritative zone for
//! `editor.land`, resolving every in-zone name to loopback.
//!
//! `Catalog::lookup` answers `REFUSED` for any name without a matching handler,
//! so this single upsert is the whole forward policy: there is no upstream
//! forwarder and no separate allowlist that could drift from it. A new
//! resolvable or forwardable domain is added here, in one place.
//!
//! ## What it refuses
//!
//! - A port: a catalog maps zone names to handlers, and the records it serves
//!   are `127.0.0.1` addresses that carry no port. The port the server binds is
//!   owned by `Server::Serve` and by `start` in the crate root. An earlier
//!   signature accepted a port here and ignored it, so a caller could believe
//!   it had configured the bind.

use std::sync::Arc;

use anyhow::Result;
use hickory_server::zone_handler::Catalog;

pub fn Fn() -> Result<Catalog> {
	let mut Catalog = Catalog::new();

	let EditorLandOrigin =
		hickory_proto::rr::Name::from_ascii("editor.land.").unwrap();

	// The handler comes from `Zone::Authority::Fn`, which loads the SOA/NS/A
	// records `Zone::Record::Fn` builds. Building an `empty` handler here
	// instead would upsert an authority that answers every in-zone name with
	// NXDOMAIN.
	let Authority = crate::Zone::Authority::Fn()?;

	let EditorLandLower = hickory_proto::rr::LowerName::from(&EditorLandOrigin);

	let AuthorityArc = Arc::new(Authority);

	Catalog.upsert(EditorLandLower, vec![AuthorityArc]);

	Ok(Catalog)
}
