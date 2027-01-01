//! # Cache::Put: insert a positive answer with a TTL
//!
//! ## Contract
//!
//! - `Fn(<Table>, <Key>, <Addresses>, <Ttl>, <Now>)`: stores `Addresses` under
//!   `Key` with expiry `Now + Ttl`; an empty address list, a zero TTL or an
//!   expiry overflow is a no-op.
//! - Purges entries whose `Expires <= Now` before inserting; when the table is
//!   full and `Key` is new, evicts the entry with the earliest expiry.
//!
//! ## Limits
//!
//! - Does not refresh an existing entry's expiry on a cache hit; only a new
//!   positive lookup calls `Put`. No negative caching.

pub(crate) fn Fn(
	Table: &mut Table,

	Key: String,

	Addresses: Vec<SocketAddr>,

	Ttl: Duration,

	Now: Instant,
) {
	if Ttl.is_zero() || Addresses.is_empty() {
		return;
	}

	let Some(Expires) = Now.checked_add(Ttl) else {
		return;
	};

	*Table = std::mem::take(Table)
		.into_iter()
		.filter(|(_, Existing)| Existing.Expires > Now)
		.collect();

	if !Table.contains_key(&Key) && Table.len() >= MaxCacheEntries::Const {
		if let Some(Oldest) = Table
			.iter()
			.min_by_key(|(_, Existing)| Existing.Expires)
			.map(|(OldestKey, _)| OldestKey.clone())
		{
			Table.remove(&Oldest);
		}
	}

	Table.insert(Key, Entry { Addresses, Expires });
}

use std::{
	net::SocketAddr,
	time::{Duration, Instant},
};

use super::{Entry, Table};
use crate::Resolver::Tokio::MaxCacheEntries;
