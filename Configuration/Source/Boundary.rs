//! # Mist::Boundary: the product-plane boundary gate
//!
//! ## Contract
//!
//! - Delegates every rule to `Common::Boundary`: `Scan::Scan_Text::Fn`,
//!   `Scan::Deps_Of::Fn`, `Scan::Facades_Of::Fn`, `Report::Fn`, `Check::Fn`,
//!   and the `Summary` type and forbidden tables in `Constants`.
//! - `Report::Fn(MistRoot)` scans the Mist tree with the silent-null scan
//!   enabled; `Check::Fn(MistRoot)` refuses as `mist_boundary refused:
//!   <detail>`.
//! - `MUST NOT` read a source key to decide.
//!
//! ## Limits
//!
//! - `Scan_Text` and `Deps_Of` scan text (`//` comments outside string and
//!   char literals are stripped); `Facades_Of` parses Rust with `syn`.
//! - Mist has no generated tree; the gate does not read Water ledgers.

pub mod Check;

pub mod Constants;

pub mod Report;

pub mod Scan;

pub mod Summary;
