//! # Boundary::Report: the product-plane boundary report
//!
//! ## Contract
//!
//! - `Fn(<MistRoot>) -> Result<Summary::BoundarySummaryType, String>`:
//!   delegates to `Common::Boundary::Report_With(<MistRoot>, true)`
//!   (silent-null scan enabled).
//!
//! ## Limits
//!
//! - `Scan_Text` and `Deps_Of` scan text; `Facades_Of` parses Rust with `syn`.

/// Builds the boundary report for `MistRoot`.
pub fn Fn(MistRoot: &Path) -> Result<Summary::BoundarySummaryType, String> {
	Common::Boundary::Report_With(MistRoot, true)
}

use std::path::Path;

use super::Summary;
