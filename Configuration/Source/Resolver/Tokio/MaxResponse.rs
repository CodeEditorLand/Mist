//! # Tokio::MaxResponse: the accepted DNS message size
//!
//! ## Contract
//!
//! - `Const: usize = 4096`: the receive buffer size used by
//!   `Tokio::Struct::ResolveName` for one UDP reply.
//!
//! ## Limits
//!
//! - A reply larger than 4096 bytes is truncated and fails parsing; no TCP
//!   fallback exists.

/// Maximum DNS message size accepted from the loopback server.
pub(super) const Const:usize = 4096;
