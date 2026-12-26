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

	let Setting = std::env::var("MistDNS")
		.ok()
		.or_else(|| option_env!("MistDNS").map(|Value| Value.to_string()))
		.unwrap_or_else(|| String::from("Disabled"));

	Enabled_Value::Fn(&Setting)
}

use super::Enabled_Value;
