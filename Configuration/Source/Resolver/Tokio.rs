//! # Resolver::Tokio: the stub resolver
//!
//! ## Contract
//!
//! - `Struct`: zero-size placeholder for the hickory client that would query
//!   Mist's own DNS server over loopback.
//! - `MUST NOT` carry state or behaviour: the type has no fields and no
//!   methods, so no port or query can be read from it (mechanism: type
//!   definition).
//!
//! ## Limits
//!
//! - Declaration only: nothing in this type sends a query.

/// Zero-size placeholder for the hickory resolver client.
pub struct Struct;
