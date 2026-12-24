//! # Server::Test: the loopback server unit tests
//!
//! ## Contract
//!
//! - One test per leaf: `BuildCatalog` (`Server::Build::Fn` succeeds) and
//!   `SocketAddressIsLoopback` (a `127.0.0.1` socket address reports loopback).
//!
//! ## Limits
//!
//! - No socket is bound; the tests exercise the catalog builder and the
//!   loopback address predicate only.

mod BuildCatalog;

mod SocketAddressIsLoopback;
