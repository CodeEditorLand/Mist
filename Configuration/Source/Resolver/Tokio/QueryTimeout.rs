//! # Tokio::QueryTimeout: the fixed UDP query timeout
//!
//! ## Contract
//!
//! - `Const: Duration = 2 s`: the timeout `Tokio::Struct::ResolveName` applies
//!   to one UDP query.
//!
//! ## Limits
//!
//! - Fixed at 2 seconds; no retry is performed.

use std::time::Duration;

/// Fixed UDP query timeout.
pub(super) const Const:Duration = Duration::from_secs(2);
