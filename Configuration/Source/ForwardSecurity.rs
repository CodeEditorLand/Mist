//! # Mist::ForwardSecurity: the DNS forward boundary
//!
//! ## What this is
//!
//! Mist does not forward DNS: `Server::Build::Fn` holds exactly one zone
//! handler for `editor.land.` built by `Zone::Authority::Fn` from
//! `Zone::Record::Fn` SOA/NS/A records, so hickory answers in-zone queries
//! authoritatively and `REFUSED` for every other name; `Server::Serve` binds
//! UDP/TCP to loopback only and `Resolver::Loopback::Struct` short-circuits
//! `*.editor.land` to `127.0.0.1`.
//!
//! ## What it refuses
//!
//! - No allowlist and no forwarder: any name outside `editor.land.` has no zone
//!   handler and is refused; `tests/integration.rs` pins both halves.
