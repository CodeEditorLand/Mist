//! # Zone::Authority: the `editor.land` handler
//!
//! ## What this is
//!
//! A primary `InMemoryZoneHandler` for `editor.land.` holding the records
//! `Zone::Record::Fn` produces, with AXFR transfers denied.
//!
//! ## What it refuses
//!
//! - A transfer: `AxfrPolicy::Deny`.

use anyhow::Result;
use hickory_proto::rr::Name;
use hickory_server::{
	net::runtime::TokioRuntimeProvider,
	store::in_memory::InMemoryZoneHandler,
};

use super::{Handler, Record};

pub fn Fn() -> Result<InMemoryZoneHandler<TokioRuntimeProvider>> {
	let Origin = Name::from_ascii("editor.land.").unwrap();

	let Records = Record::Fn()?;

	Handler::Fn(Origin, Records)
}
