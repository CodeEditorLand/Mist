//! # Zone::Test: the zone record unit tests
//!
//! ## Contract
//!
//! - One test per leaf: `ZoneCreation` (`Zone::Record::Fn` returns a non-empty
//!   record set) and `ZoneHasLoopbackRecords` (every `A` record resolves to
//!   `127.x.x.x`).
//!
//! ## Limits
//!
//! - No handler is built or queried; the tests inspect the record list only.

mod ZoneCreation;

mod ZoneHasLoopbackRecords;
