//! # Zone::Authority: the `editor.land` handler
//!
//! ## Contract
//!
//! - `Fn() -> Result<InMemoryZoneHandler<TokioRuntimeProvider>>`: builds the
//!   primary handler for `editor.land.` from `Zone::Record::Fn` through
//!   `Zone::Handler::Fn`.
//! - `MUST` deny AXFR transfers: the handler is built with `AxfrPolicy::Deny`
//!   (mechanism: `Zone::Handler::Fn` call argument).
//! - Refuses a record set that fails to build or load as `Err` (mechanism:
//!   `Result` from `Record::Fn()?` and `Handler::Fn`).
//!
//! ## Limits
//!
//! - The origin is hard-coded to `editor.land.`; another origin is
//!   `Zone::Custom::Fn`.

/// Builds the authoritative handler for the `editor.land.` zone.
///
/// # Errors
///
/// Returns `Err` when the zone records cannot be built or loaded.
pub fn Fn() -> Result<InMemoryZoneHandler<TokioRuntimeProvider>> {

	Handler::Fn(Name::from_ascii("editor.land.").unwrap(), Record::Fn()?)
}

use anyhow::Result;

use hickory_proto::rr::Name;

use hickory_server::{
	net::runtime::TokioRuntimeProvider,
	store::in_memory::InMemoryZoneHandler,
};

use super::{Handler, Record};
