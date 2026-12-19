//! # WebSocket::Timeout: the per-request deadline
//!
//! ## Contract
//!
//! - `Fn() -> Duration`: returns `Const` (30 s), or a 1-second fallback with a
//!   `tracing::warn!` when `Const` is zero (mechanism: `if Const.is_zero()`).
//! - `Const: Duration`: the configured deadline, read by `Fn` alone.
//! - `MUST NOT` return a zero deadline: a zero degrades to one second rather
//!   than cancelling every invoke immediately.
//!
//! ## Limits
//!
//! - Compile-time only: the deadline is not runtime-configurable, and the
//!   fallback is one second rather than the configured value.
//!
//! Because: the guard keeps a future edit from silently turning every invoke
//! into an immediate-cancel loop.

use std::time::Duration;

/// Configured per-request deadline; read by [`Fn`] alone.
const Const:Duration = Duration::from_secs(30);

/// Returns the per-request deadline, falling back to one second when
/// `Const` is zero.
pub fn Fn() -> Duration {
	if Const.is_zero() {
		tracing::warn!(
			target:"Mist::WebSocket",

			"invalid zero request timeout; using 1 s fallback"
		);

		return Duration::from_secs(1);
	}

	Const
}
