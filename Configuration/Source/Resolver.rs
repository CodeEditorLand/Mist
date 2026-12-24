//! # Mist::Resolver: DNS resolution for the private network
//!
//! ## Contract
//!
//! - Declares `Land`, `Loopback` and `Tokio`.
//! - `Loopback::Struct` answers `*.editor.land` with `127.0.0.1` and yields no
//!   address for any other name, so `reqwest` falls through to system
//!   resolution (mechanism: `match` in `Resolve::resolve`).
//! - `MUST NOT` resolve a name outside the zone here: the out-of-zone arm
//!   returns an empty iterator (mechanism: `match`).
//! - `Tokio::Struct` (built by `Land::Fn`) queries Mist's own DNS server on
//!   `127.0.0.1:<Port>` over UDP with `hickory-proto` messages and implements
//!   `reqwest::dns::Resolve` (mechanism: `ResolveName` + `UdpSocket`).
//!
//! ## Limits
//!
//! - `Tokio::Struct` performs A-record UDP queries only; it does not validate
//!   DNSSEC or retry over TCP.
//! - Schema index: this file declares its child modules and holds no definition
//!   of its own; `Test` is a `#[cfg(test)]` module.

pub mod Land;

pub mod Loopback;

pub mod Tokio;

#[cfg(test)]
mod Test;
