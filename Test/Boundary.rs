//! # Mist::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Common::Boundary_Tests!(Mist)`: the shared boundary gate tests from
//!   `Common::Boundary` (`Boundary::Scan::Scan_Text::Fn`,
//!   `Boundary::Scan::Deps_Of::Fn`, `Boundary::Scan::Facades_Of::Fn`,
//!   `Boundary::Report::Fn` and `Boundary::Check::Fn`).
//! - `MUST` the live Mist tree have no forbidden references, research files,
//!   forbidden dependencies, local ledgers or facades, `Silent == 0`,
//!   `Plane_Declared`, and `Check` passes with the exact counts.
//!
//! ## Limits
//!
//! - `Scan_Text` and `Deps_Of` scan text (`//` comments outside string and
//!   char literals are stripped); `Facades_Of` parses Rust with `syn`.
//! - Mist has no generated tree, so the gate does not read Water ledgers.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

Common::Boundary_Tests!(Mist);
