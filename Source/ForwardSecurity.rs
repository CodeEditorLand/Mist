//! # DNS Forward Boundary
//!
//! Mist does not forward DNS. The catalog built by `Server::BuildCatalog`
//! holds exactly one zone handler, for `editor.land.`, so hickory answers
//! queries inside that zone authoritatively and answers `REFUSED` for every
//! other name: `Catalog::lookup` returns `REFUSED` whenever no zone handler
//! matches the query name.
//!
//! That handler is built by `Zone::EditorLandAuthority`, which loads the
//! SOA/NS/A records `Zone::EditorLandZone` produces, so in-zone answers are
//! authoritative and carry those records.
//!
//! ```text
//! Query --> Inside editor.land.? --yes--> Authoritative answer (127.x.x.x)
//!                |
//!                no
//!                v
//!          REFUSED (no zone handler, no forwarder)
//! ```
//!
//! ## Why there is no allowlist here
//!
//! A list of domains that may be forwarded would have no consumer: nothing in
//! Mist talks to an upstream resolver, so editing such a list would change no
//! behaviour while reading like a security control. The one name the previous
//! list authorised, `update.editor.land.`, was itself inside the
//! authoritative zone, so it could never have been forwarded in the first
//! place.
//!
//! ## Where the boundary is enforced
//!
//! The policy has a single owner, and adding a resolvable or forwardable
//! domain is a one-line change there:
//!
//! * `Server::BuildCatalog` - the only zone upsert. A name with no matching
//!   zone handler is refused.
//! * `Server::Serve` - binds UDP and TCP to loopback only, so the boundary
//!   cannot be reached from the network.
//! * `Resolver::Loopback::Struct` - `*.editor.land` short-circuits to
//!   `127.0.0.1`; every other name falls through to the system resolver.
//!
//! `tests/integration.rs` pins both halves: that names outside `editor.land.`
//! have no handler, and that this module keeps no forwarding claim.
