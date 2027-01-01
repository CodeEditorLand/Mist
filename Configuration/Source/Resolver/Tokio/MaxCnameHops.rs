//! # Tokio::MaxCnameHops: the CNAME chain bound
//!
//! ## Contract
//!
//! - `Const: usize = 8`: maximum CNAME hops followed inside one reply
//!   (`Reply::Fn`) and maximum cross-reply CNAME redirects followed by
//!   `ResolveCandidate` and `ResolveRecords`; exceeding the bound or revisiting
//!   a name is an error.
//!
//! ## Limits
//!
//! - Bounds work, not time: each hop still gets the normal query timeout and
//!   the whole chain is not wrapped in a single deadline. A reply may spend its
//!   own per-reply hop budget and then ask for one cross-reply redirect, so the
//!   worst case is bounded by the product of the two limits.

/// Maximum CNAME hops followed for one lookup.
pub(super) const Const: usize = 8;
