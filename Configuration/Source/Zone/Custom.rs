//! # Zone::Custom: a handler for an arbitrary origin
//!
//! ## Contract
//!
//! - `Fn(<Origin>, <Records>) ->
//!   Result<InMemoryZoneHandler<TokioRuntimeProvider>>`: builds a primary
//!   handler for the supplied origin and record set through
//!   `Zone::Handler::Fn`.
//! - Refuses a record set with no SOA for the origin: `Err` rather than an
//!   empty zone (mechanism: `Zone::Handler::Fn` `Require_Anyhow` + `Result`).
//!
//! ## Limits
//!
//! - Records are inserted as supplied: no loopback filter and no origin check
//!   is applied here beyond the SOA lookup.

use anyhow::Result;
use hickory_proto::rr::{Name, Record};
use hickory_server::{
	net::runtime::TokioRuntimeProvider,
	store::in_memory::InMemoryZoneHandler,
};

use super::Handler;

/// Build a primary handler for `Origin` and `Records` through
/// `Zone::Handler::Fn`.
///
/// # Errors
///
/// Returns `Err` when `Records` has no SOA for `Origin`.
pub fn Fn(
	Origin:&Name,

	Records:Vec<Record>,
) -> Result<InMemoryZoneHandler<TokioRuntimeProvider>> {
	Handler::Fn(Origin.clone(), Records)
}
