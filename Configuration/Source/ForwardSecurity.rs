//! # Mist::ForwardSecurity: the DNS forward boundary
//!
//! ## Contract
//!
//! - `MUST NOT` forward DNS: `Server::Build::Fn` upserts exactly one zone
//!   handler, built by `Zone::Authority::Fn` from `Zone::Record::Fn` SOA/NS/A
//!   records, so hickory answers in-zone queries authoritatively and `REFUSED`
//!   for every other name (mechanism: `Catalog::lookup`).
//! - `MUST` bind only loopback: `Server::Serve::Fn` checks the requested
//!   address, the bound UDP socket and the bound TCP listener (mechanism:
//!   `match` on `IpAddr::is_loopback` and `M!(Guard(..))` returning `Err`).
//! - `Resolver::Loopback::ResolverLoopback` short-circuits `*.editor.land` to `127.0.0.1`
//!   and yields no address for any other name (mechanism:
//!   `reqwest::dns::Resolve` implementation).
//!
//! ## Limits
//!
//! - Nothing at this level: documentation-only module; the boundary is enforced
//!   by `Server::Build`, `Server::Serve` and `Resolver::Loopback`.
//! - There is no allowlist and no upstream forwarder to edit;
//!   `Test/Integration.rs` pins both halves.
