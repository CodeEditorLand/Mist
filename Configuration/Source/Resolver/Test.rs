//! # Resolver::Test: the resolver unit tests
//!
//! ## Contract
//!
//! - One test per leaf: `ResolverCreation` (`Land::Fn` carries the reserved
//!   port), `LandDNSResolverCreation` (`Loopback::ResolverLoopback` answers
//!   `*.editor.land` with `127.0.0.1:0` and out-of-zone names with nothing) and
//!   `EditorLandDomainDetection` (the suffix predicate).
//!
//! ## Limits
//!
//! - No network query is made; `Loopback::ResolverLoopback` short-circuits in
//!   memory.

mod EditorLandDomainDetection;

mod LandDNSResolverCreation;

mod ResolverCreation;
