//! # Resolver::Land: build the stub
//!
//! ## What this is
//!
//! Returns the zero-size `Resolver::Tokio::Struct` that stands in for the
//! in-zone resolver.
//!
//! ## What it refuses
//!
//! - A port it would silently swallow: the argument is reserved for the client
//!   that is not wired up, and nothing reads it.

pub fn Fn(_ReservedPort:u16) -> super::Tokio::Struct { super::Tokio::Struct }
