//! # Resolver::Tokio: the loopback DNS client resolver
//!
//! ## Contract
//!
//! - `ResolverTokio` holds the port of Mist's own DNS server on `127.0.0.1`, a
//!   per-instance TTL-aware positive-answer cache, opt-in search domains and
//!   opt-in hosts entries; its methods live in child leaves (`New`, `Port`,
//!   `WithSearchDomains`, `WithHosts`, `Exchange`, `ResolveName`,
//!   `ResolveCandidate`, `ResolveRecords`, `ImplResolve`), its protocol helpers
//!   in `Reply`, `Search`, `Hosts`, `Cache`, `Wire`, `UDPExchange` and
//!   `TCPExchange`, and its private limits in `MaxResponse`, `QueryTimeout`,
//!   `MaxAttempts`, `MaxCnameHops` and `MaxCacheEntries`.
//! - `New(<Port>) -> Struct`: builds a resolver with an empty cache, no search
//!   domains and no hosts entries; every query targets `127.0.0.1:<Port>`.
//! - `WithSearchDomains(<Domains>) -> Struct`: replaces the search suffixes
//!   tried for relative names; `WithHosts(<Text>) -> Struct`: replaces the
//!   parsed `/etc/hosts`-style entries. Both default to empty, so `New` behaves
//!   as a literal-name resolver until configured.
//! - `ResolveName(<Name>) -> Result<Vec<SocketAddr>>`: checks configured hosts
//!   entries for an exact name first, expands relative names through
//!   `Search::Fn`, and for each candidate returns a live cache entry when
//!   present or queries the loopback server: `A` then `AAAA` over UDP with one
//!   retry on timeout, DNS-over-TCP on the same loopback port when the UDP
//!   reply has the TC bit set, CNAME chains followed within and across replies
//!   up to `MaxCnameHops::Const` with loop rejection, `A`/`AAAA` answers
//!   returned as `SocketAddr`s with port `0`, positive answers cached for the
//!   minimum answer TTL, and `NXDomain`/`Refused` treated as an empty list.
//! - `ResolveRecords(<Name>, <RecordType>) -> Result<Vec<Record>>`: returns the
//!   requested record type (`A`, `AAAA`, `CNAME`, `NS`, `SOA`, `MX`, `TXT`,
//!   ...; `ANY` returns every answer owned by the queried name) with the same
//!   UDP/TCP transport and CNAME following; negative or refused answers yield
//!   an empty list.
//! - `resolve(<Name>) -> Resolving`: `reqwest::dns::Resolve` adapter over
//!   `ResolveName`; an empty list is yielded as an empty iterator so `reqwest`
//!   can fall through to system resolution, and transport or server failures
//!   are returned as errors.
//! - `MUST NOT` contact any address other than `127.0.0.1:<Port>`: the UDP
//!   socket binds and connects to loopback and the TCP fallback connects to the
//!   same loopback address (mechanism: `SocketAddr::new` in `Exchange`,
//!   `UdpSocket::connect` and `TcpStream::connect`).
//!
//! ## Limits
//!
//! - No DNSSEC validation: the resolver does not send the DO bit and does not
//!   validate RRSIG/DNSKEY/DS records or trust anchors; `hickory-proto` is used
//!   only for message encoding and parsing, and the `AD` flag is never trusted.
//! - No EDNS0/OPT, DNS-over-TLS/HTTPS, 0x20 encoding, upstream forwarding or
//!   system-resolver fallback: only the loopback server is queried.
//! - Cache: positive `ResolveName` answers only, per resolver instance (clones
//!   share it through `Arc`), at most `MaxCacheEntries::Const` entries, expiry
//!   at the minimum answer TTL (`0` is not cached); there is no negative
//!   caching, TTL refresh or stale-while-revalidate.
//! - Hosts entries are opt-in text only: the resolver never reads a system
//!   hosts file implicitly. Search domains are opt-in and default to empty.
//! - Timeouts are fixed at `QueryTimeout::Const` per UDP attempt and per TCP
//!   connect/write/read phase; there is no jitter, backoff or parallel query.
//! - `A` and `AAAA` queries are issued sequentially; an `AAAA` failure is
//!   ignored only when the `A` reply already supplied addresses.

mod ImplResolve;

mod Cache;

mod Exchange;

mod Hosts;

mod MaxAttempts;

mod MaxCacheEntries;

mod MaxCnameHops;

mod MaxResponse;

mod New;

mod Port;

mod QueryTimeout;

mod Reply;

mod ResolveCandidate;

mod ResolveName;

mod ResolveRecords;

mod Search;

mod TCPExchange;

mod UDPExchange;

mod Wire;

mod WithHosts;

mod WithSearchDomains;

#[cfg(test)]
mod Test;

/// Loopback DNS resolver targeting Mist's own server on `127.0.0.1:<Port>`.
#[derive(Clone, Debug)]
pub struct ResolverTokio {
	/// Port Mist's DNS server is listening on (UDP and TCP).
	Port: u16,

	/// Per-resolver TTL-aware cache of positive address answers.
	Cache: Arc<Mutex<Cache::Table>>,

	/// Search suffixes tried for relative names; empty means literal only.
	Search: Vec<String>,

	/// Opt-in `/etc/hosts`-style entries checked before DNS.
	Hosts: Arc<Hosts::Table>,
}

use std::sync::{Arc, Mutex};
