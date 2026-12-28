//! # Function::Enabled: whether the DNS server is enabled
//!
//! ## Contract
//!
//! - `Fn() -> bool`: reads `MistDNS` from the runtime environment first, then
//!   the compile-time value, and accepts only the spellings `Enabled_Value::Fn`
//!   accepts.
//!
//! ## Limits
//!
//! - A missing variable falls back to `Disabled`.

/// Returns whether the DNS server is enabled in the environment.
///
/// Reads `MistDNS` from the runtime environment first, then the compile-time
/// value, and treats only `Enabled`, `1`, `true` or `On` as enabled.
#[cfg(feature = "DNS")]
pub fn Fn() -> bool {
	let Runtime = Hosted::Environment::Read::String(
		Hosted::Environment::Typed::MistDNS,
	);

	let Setting =
		Runtime.as_deref().or(option_env!("MistDNS")).unwrap_or("Disabled");

	Enabled_Value::Fn(Setting)
}

use super::Enabled_Value;
