//! # Resolver::Land: build the stub
//!
//! ## Contract
//!
//! - `Fn(<ReservedPort>) -> Resolver::Tokio::Struct`: returns the zero-size
//!   stub that stands in for the in-zone resolver.
//! - `MUST NOT` read the port: the argument is prefixed `_ReservedPort` for the
//!   client that is not wired up (mechanism: unused parameter).
//!
//! ## Limits
//!
//! - No lookup is performed: the returned `Tokio::Struct` has no fields or
//!   methods.

/// Returns the zero-size stub that stands in for the in-zone resolver.
pub fn Fn(_ReservedPort:u16) -> super::Tokio::Struct { super::Tokio::Struct }
