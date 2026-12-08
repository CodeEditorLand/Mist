//! # Resolver::Tokio: the stub resolver
//!
//! ## What this is
//!
//! A zero-size placeholder for the hickory client that would query Mist's own
//! DNS server over loopback.
//!
//! ## What it refuses
//!
//! - A claim of behaviour: nothing in this type sends a query, so nothing may
//!   read a port out of it.

pub struct Struct;
