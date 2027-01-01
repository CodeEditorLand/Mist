//! # Tokio::Cache: the resolver's TTL-aware positive-answer cache
//!
//! ## Contract
//!
//! - `Entry` holds cached `SocketAddr`s and the `Instant` at which they expire;
//!   `Table` maps a lower-cased FQDN key to one `Entry`.
//! - `Get::Fn(<Table>, <Key>, <Now>) -> Option<Vec<SocketAddr>>`: returns a
//!   clone of the cached addresses only while `Expires > Now`.
//! - `Put::Fn(<Table>, <Key>, <Addresses>, <Ttl>, <Now>)`: inserts a positive
//!   answer with expiry `Now + Ttl`, skipping empty address lists, zero TTL and
//!   expiry overflow; purges expired entries and evicts the entry with the
//!   earliest expiry when the table is full (`MaxCacheEntries::Const`).
//!
//! ## Limits
//!
//! - Positive address answers only: no negative caching, no TTL decrement, no
//!   stale-while-revalidate and no persistence across resolver instances.
//! - Keyed by lower-cased FQDN alone; the table is owned by one resolver and
//!   therefore one loopback port.

pub(super) mod Get;

pub(super) mod Put;

/// One cached positive answer and the instant at which it expires.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
	/// Cached addresses with port `0`.
	pub(crate) Addresses: Vec<SocketAddr>,

	/// Instant after which the entry must not be served.
	pub(crate) Expires: Instant,
}

/// Cache table keyed by lower-cased FQDN.
pub(crate) type Table = BBTreeMap<String, Entry>;

use std::{net::SocketAddr, time::Instant};

use bbtree::unsync::BBTreeMap;
