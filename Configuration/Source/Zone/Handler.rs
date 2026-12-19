//! # Zone::Handler: load records into a zone handler
//!
//! ## Contract
//!
//! - `Fn(<Origin>, <Records>) ->
//!   Result<InMemoryZoneHandler<TokioRuntimeProvider>>`: reads the SOA serial,
//!   creates an `empty` primary handler with `AxfrPolicy::Deny` and
//!   `upsert_mut`s each record.
//! - Refuses a record list with no SOA: `Err` naming the origin (mechanism:
//!   `Require_Anyhow` + `Result`).
//! - Refuses a record that fails to insert: `Err` naming the record and the
//!   zone (mechanism: `M!(Guard(..))` + `Result`).
//!
//! ## Limits
//!
//! - Every record is upserted with the SOA's serial; the caller's records are
//!   consumed and not reordered or validated beyond the insert.
//!
//! Because: `InMemoryZoneHandler::new` takes records already grouped into a
//! `BTreeMap<RrKey, RecordSet>` and calls `upsert_mut` internally, so flat
//! `Vec<Record>` input goes straight to `upsert_mut` on an `empty` handler.

use anyhow::{Result, anyhow};
use hickory_proto::rr::{Name, RData, Record};
use hickory_server::{
	net::runtime::TokioRuntimeProvider,
	store::in_memory::InMemoryZoneHandler,
	zone_handler::{AxfrPolicy, ZoneType},
};

/// Loads `Records` into an empty primary zone handler for `Origin`.
///
/// # Errors
///
/// Returns `Err` when `Records` has no SOA record or when a record fails
/// to insert.
pub(crate) fn Fn(
	Origin:Name,

	Records:Vec<Record>,
) -> Result<InMemoryZoneHandler<TokioRuntimeProvider>> {
	let SOASerial = M!(Records
		.iter()
		.find_map(|Record| {
			match &Record.data {
				RData::SOA(SOA) => Some(SOA.serial),

				_ => None,
			}
		})
		|> Require_Anyhow("zone {Origin} must carry an SOA record"))?;

	let mut Authority = InMemoryZoneHandler::<TokioRuntimeProvider>::empty(
		Origin.clone(),
		ZoneType::Primary,
		AxfrPolicy::Deny,
		None,
	);

	for Record in Records {
		let RecordName = Record.name.clone();

		let RecordType = Record.record_type();

		M!(Guard(
			Authority.upsert_mut(Record, SOASerial),
			anyhow!(
				"failed to insert {RecordName} {RecordType} into zone {Origin}"
			)
		));
	}

	Ok(Authority)
}
