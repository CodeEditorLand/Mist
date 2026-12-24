//! # Error::ImplError: `std::error::Error` marker for the typed invoke failures
//!
//! ## Contract
//!
//! - `impl std::error::Error for Enum {}`: the marker impl with no overrides.
//!
//! ## Limits
//!
//! - No source chain or backtrace; `Display` owns the message.

use super::Enum;

impl std::error::Error for Enum {}
