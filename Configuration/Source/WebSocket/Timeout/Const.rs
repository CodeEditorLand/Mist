//! # Timeout::Const: the default per-request deadline
//!
//! ## Contract
//!
//! - `Const: Duration = 30 s`: the default deadline returned by `Timeout::Fn`
//!   when `LAND_MIST_WS_TIMEOUT_MS` is missing or unparsable.
//!
//! ## Limits
//!
//! - Fixed at 30 seconds; only the environment override changes the deadline.

/// Configured per-request deadline; read by [`Fn`](super::Fn) alone.
pub(super) const Const: Duration = Duration::from_secs(30);

use std::time::Duration;
