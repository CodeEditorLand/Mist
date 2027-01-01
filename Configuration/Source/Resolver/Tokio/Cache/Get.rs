//! # Cache::Get: read a live cache entry
//!
//! ## Contract
//!
//! - `Fn(<Table>, <Key>, <Now>) -> Option<Vec<SocketAddr>>`: returns a clone of
//!   the cached addresses only when the entry exists and `Expires > Now`.
//!
//! ## Limits
//!
//! - An expired entry is reported as a miss but is not removed here; `Put`
//!   purges expired entries on its next insertion.

pub(crate) fn Fn(
	Table: &Table,

	Key: &str,

	Now: Instant,
) -> Option<Vec<SocketAddr>> {
	match Table.get(Key) {
		Some(Existing) if Existing.Expires > Now => {
			Some(Existing.Addresses.clone())
		},

		_ => None,
	}
}

use std::{net::SocketAddr, time::Instant};

use super::Table;
