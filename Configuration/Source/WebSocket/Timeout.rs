//! # WebSocket::Timeout: the per-request deadline
//!
//! ## What this is
//!
//! The time `invoke` waits for a reply before treating a still-connected peer
//! as silent. The guard returns the configured value, or a short fallback with
//! a warning, so a future edit cannot silently turn every invoke into an
//! immediate-cancel loop.
//!
//! ## What it refuses
//!
//! - A zero deadline: it degrades to one second and warns, rather than
//!   panicking or reporting a false success.
//!
//! Implementation detail: `Const` is the configured deadline, read by `Fn`
//! alone.

use std::time::Duration;

const Const:Duration = Duration::from_secs(30);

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
