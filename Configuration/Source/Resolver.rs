//! # Mist::Resolver: DNS resolution for the private network
//!
//! ## Contract
//!
//! - Declares `Land`, `Loopback` and `Tokio`.
//! - `Loopback::ResolverLoopback` answers `*.editor.land` with `127.0.0.1` and
//!   yields no address for any other name, so `reqwest` falls through to system
//!   resolution (mechanism: `match` in `Resolve::resolve`).
//! - `MUST NOT` resolve a name outside the zone here: the out-of-zone arm
//!   returns an empty iterator (mechanism: `match`).
//! - `Tokio::ResolverTokio` (built by `Land::Fn`) queries Mist's own DNS server
//!   on `127.0.0.1:<Port>` over UDP with `hickory-proto` messages, retries a
//!   timed-out UDP attempt once, falls back to DNS-over-TCP on the same
//!   loopback port when the reply carries the TC bit, follows CNAME chains with
//!   a bounded loop check, queries both `A` and `AAAA` for addresses, supports
//!   typed record lookups (`ResolveRecords`), keeps a TTL-aware positive-answer
//!   cache, and implements `reqwest::dns::Resolve` (mechanism: `Exchange` +
//!   `ResolveName` + `UdpSocket`/`TcpStream`).
//! - `Tokio::ResolverTokio::WithSearchDomains` and `WithHosts` opt in to search
//!   suffix expansion and `/etc/hosts`-style entries; both default to empty.
//!
//! ## Limits
//!
//! - `Tokio::ResolverTokio` does not validate DNSSEC (no DO bit, no
//!   RRSIG/DNSKEY/DS validation and no trust anchors); it never forwards to an
//!   upstream or system resolver and caches positive answers only.
//! - Schema index: this file declares its child modules and holds no definition
//!   of its own; `Test` is a `#[cfg(test)]` module.

pub mod Land;

pub mod Loopback;

pub mod Tokio;

#[cfg(test)]
mod Test;
