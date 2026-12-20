//! # WebSocket::Timeout: the per-request deadline
//!
//! ## Contract
//!
//! - `Fn() -> Duration`: returns `LAND_MIST_WS_TIMEOUT_MS` (milliseconds) when
//!   it parses to a positive number, else `Const` (30 s); a zero value falls
//!   back to one second with a `tracing::warn!`.
//! - `Const: Duration`: the default deadline, read by `Fn` alone.
//! - `MUST NOT` return a zero deadline: a zero degrades to one second rather
//!   than cancelling every invoke immediately.
//!
//! ## Limits
//!
//! - The override is read from the environment on each call; an unparsable or
//!   zero value is ignored (the fallback is one second rather than the
//!   configured value).
//!
//! Because: the guard keeps a future edit from silently turning every invoke
//! into an immediate-cancel loop.

use std::time::Duration;

/// Configured per-request deadline; read by [`Fn`] alone.
const Const:Duration = Duration::from_secs(30);

/// Returns the per-request deadline: `LAND_MIST_WS_TIMEOUT_MS` when positive,
/// else `Const`, falling back to one second when the result is zero.
pub fn Fn() -> Duration {
	let Configured = std::env::var("LAND_MIST_WS_TIMEOUT_MS")
		.ok()
		.and_then(|Value| Value.parse::<u64>().ok())
		.filter(|Millis| *Millis > 0)
		.map(Duration::from_millis)
		.unwrap_or(Const);

	if Configured.is_zero() {
		tracing::warn!(
			target:"Mist::WebSocket",

			"invalid zero request timeout; using 1 s fallback"
		);

		return Duration::from_secs(1);
	}

	Configured
}
