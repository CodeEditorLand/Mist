//! # Scan::Facades_Of: `pub use` facade lines in product source
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Vec<(usize, String)>`: delegates to
//!   `Common::Boundary::Scan::Facades_Of::Fn`.
//!
//! ## Limits
//!
//! - Delegates to Common's syn-backed scan, so it parses Rust and reports
//!   cross-plane `pub use` items.

/// `pub use` facade lines found in product source, line-numbered.
pub fn Fn(Text: &str) -> Vec<(usize, String)> {
	Common::Boundary::Scan::Facades_Of::Fn(Text)
}
