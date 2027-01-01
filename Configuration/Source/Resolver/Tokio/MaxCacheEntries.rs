//! # Tokio::MaxCacheEntries: the resolver cache capacity
//!
//! ## Contract
//!
//! - `Const: usize = 256`: maximum live entries kept by `Cache::Put::Fn`; when
//!   full, the entry with the earliest expiry is evicted before insertion.
//!
//! ## Limits
//!
//! - Per resolver instance; a fresh `Struct` starts empty.

/// Maximum number of entries kept in one resolver cache.
pub(super) const Const: usize = 256;
