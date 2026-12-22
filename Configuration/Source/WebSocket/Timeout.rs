//! # WebSocket::Timeout: the per-request deadline
//!
//! ## Contract
//!
//! - `Fn() -> Duration`: returns `LAND_MIST_WS_TIMEOUT_MS` (milliseconds) when
//!   it parses to a positive number; a zero value falls back to one second with
//!   a `tracing::warn!`; a missing or unparsable value returns `Const` (30 s).
//! - `Const: Duration`: the default deadline, read by `Fn` alone.
//! - `MUST NOT` return a zero deadline: a zero degrades to one second rather
//!   than cancelling every invoke immediately.
//!
//! ## Limits
//!
//! - The override is read from the environment on each call; an unparsable or
//!   missing value uses `Const` (30 s), and a zero uses the one-second fallback
//!   with a warning.
//!
//! Because: the guard keeps a future edit from silently turning every invoke
//! into an immediate-cancel loop.

use std::time::Duration;

/// Configured per-request deadline; read by [`Fn`] alone.
const Const:Duration = Duration::from_secs(30);

/// Returns the per-request deadline: `LAND_MIST_WS_TIMEOUT_MS` when positive,
/// one second with a warning when zero, else `Const`.
pub fn Fn() -> Duration {

	match std::env::var("LAND_MIST_WS_TIMEOUT_MS")
		.ok()
		.map(|Value| Value.parse::<u64>())

	{
		Some(Ok(0)) => {
			tracing::warn!(
				target:"Mist::WebSocket",

				"invalid zero request timeout; using 1 s fallback"
			);

			Duration::from_secs(1)
		},

		Some(Ok(Millis)) => Duration::from_millis(Millis),

		_ => Const,
	}
}
