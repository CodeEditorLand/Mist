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
//! - Scans text, not a Rust AST.

/// Builds the boundary report for `MistRoot`.
pub fn Fn(MistRoot: &Path) -> Result<Summary::BoundarySummaryType, String> {
	Common::Boundary::Report_With(MistRoot, true)
}

use std::path::Path;

use super::Summary;
