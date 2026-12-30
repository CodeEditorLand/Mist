//! # Boundary::Check: the hard boundary gate
//!
//! ## Contract
//!
//! - `Fn(<MistRoot>) -> Result<String, String>`: delegates to
//!   `Common::Boundary::Check_Named(<MistRoot>, "mist", true)`; returns the
//!   exact counts when green and refuses as `mist_boundary refused: <detail>`.
//!
//! ## Limits
//!
//! - Runs the silent-null scan; text-only.

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
pub fn Fn(MistRoot:&Path) -> Result<String, String> {

	Common::Boundary::Check_Named(MistRoot, "mist", true)
}

use std::path::Path;
