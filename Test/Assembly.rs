//! # Mist::Test::Assembly: Element assembly declaration test
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly_Test!(Mist, "Mist")`: macro-generated
//!   test of the `Mist::Assembly` declaration.
//! - `MUST` fail the test when `Assembly::Graph` does not fold and validate, or
//!   when the declaration fails `Check` with an unaddressed material
//!   (mechanism: macro-generated assertions).
//!
//! ## Limits
//!
//! - Nothing at this level: an assertion failure fails the test; the material
//!   implementations are not exercised.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

Compositional::Element_Assembly_Test!(Mist, "Mist");
