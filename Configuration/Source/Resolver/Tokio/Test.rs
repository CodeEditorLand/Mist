//! # Tokio::Test: pure unit tests for the DNS client protocol logic
//!
//! ## Contract
//!
//! - One test leaf per concern: `DnsPacket` (A/AAAA/CNAME/NS/SOA encode and
//!   parse round trip), `Truncation` (TC bit survives the wire and a truncated
//!   reply drops answers), `ResponseCodes` (NoError/NXDomain/ Refused/ServFail
//!   classification), `CnameChain` (in-reply chain, dangling redirect, loop and
//!   hop-bound errors), `TtlExtraction` (minimum answer TTL), `CacheTtl`
//!   (expiry, zero TTL, empty answers, capacity eviction), `SearchExpansion`
//!   (relative-name candidates and dedup), `HostsParsing` (`/etc/hosts`
//!   comments, aliases, IPv6, invalid lines and lookup), `HostsOverride`
//!   (configured entries answer before any query) and `TcpFrame` (big-endian
//!   two-byte framing and length guards).
//!
//! ## Limits
//!
//! - No socket is opened and no real DNS server is contacted: every test is
//!   pure in-memory logic or a hosts-only `ResolveName` that returns before any
//!   query. The async UDP/TCP exchange paths are not exercised here.

mod CacheTtl;

mod CnameChain;

mod DnsPacket;

mod HostsOverride;

mod HostsParsing;

mod ResponseCodes;

mod SearchExpansion;

mod TcpFrame;

mod TtlExtraction;

mod Truncation;
