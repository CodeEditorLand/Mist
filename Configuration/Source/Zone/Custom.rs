//! # Zone::Custom: a handler for an arbitrary origin
//!
//! ## What this is
//!
//! Builds a primary `InMemoryZoneHandler` for the origin and record set its
//! caller supplies.
//!
//! ## What it refuses
//!
//! - A record set with no SOA for the origin: rejected rather than served as an
//!   empty zone.

use anyhow::Result;
use hickory_proto::rr::{Name, Record};
use hickory_server::{
	net::runtime::TokioRuntimeProvider,
	store::in_memory::InMemoryZoneHandler,
};

use super::Handler;

pub fn Fn(
	Origin:&Name,

	Records:Vec<Record>,
) -> Result<InMemoryZoneHandler<TokioRuntimeProvider>> {
	Handler::Fn(Origin.clone(), Records)
}
