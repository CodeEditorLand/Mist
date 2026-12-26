//! # Function::Enabled_Value: parse a `MistDNS` setting
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> bool`: true only for `Enabled`, `enabled`, `1`, `true`,
//!   `On` or `on` after trimming; everything else is false.
//!
//! ## Limits
//!
//! - Case-sensitive beyond the two spellings of `Enabled`/`On` listed; no
//!   whitespace inside the token is accepted.
//!
//! # Example
//!
//! ```rust
//! use Mist::Function::Enabled_Value;
//! assert!(Enabled_Value::Fn("Enabled"));
//! assert!(!Enabled_Value::Fn("Disabled"));
//! ```

/// Parses a `MistDNS` setting (`Enabled`, `1`, `true` or `On`).
///
/// # Example
///
/// ```rust
/// use Mist::Function::Enabled_Value;
/// assert!(Enabled_Value::Fn("Enabled"));
/// assert!(!Enabled_Value::Fn("Disabled"));
/// ```
#[cfg(feature = "DNS")]
pub fn Fn(Value:&str) -> bool {

	matches!(Value.trim(), "Enabled" | "enabled" | "1" | "true" | "On" | "on")
}
