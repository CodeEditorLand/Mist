//! # Zone::Handler: load records into a zone handler
//!
//! ## Contract
//!
//! - `Fn(<Origin>, <Records>) ->
//!   Result<InMemoryZoneHandler<TokioRuntimeProvider>>`: reads the SOA serial,
//!   creates an `empty` primary handler with `AxfrPolicy::Deny` and
//!   `upsert_mut`s each record.
//! - Refuses a record list with no SOA at the origin: `Err` naming the origin
//!   (mechanism: `Require_Anyhow` + `Result`).
//! - Refuses a record whose name is outside `Origin` and a SOA whose name is
//!   not the apex `Origin`: `Err` naming the record and the zone (mechanism:
//!   `Name::zone_of` + `Result`).
//! - Refuses a record that fails to insert: `Err` naming the record and the
//!   zone (mechanism: `M!(Guard(..))` + `Result`).
//!
//! ## Limits
//!
//! - Every record is upserted with the SOA's serial; the caller's records are
//!   consumed and not reordered, and no check beyond origin membership, apex
//!   SOA and the insert itself is applied (no loopback filter on addresses).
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
/// Returns `Err` when a record lies outside `Origin`, when a SOA is not at the
/// apex `Origin`, when `Records` has no SOA record, or when a record fails to
/// insert.
pub(crate) fn Fn(
	Origin:Name,

	Records:Vec<Record>,
) -> Result<InMemoryZoneHandler<TokioRuntimeProvider>> {

	// Every record must belong to the zone it is loaded into: a record for
	// another name would be upserted under an owner the zone never answers,
	// and a SOA below the apex would shadow the zone's own serial. Refuse
	// both rather than install a handler that silently cannot serve them.
	for Record in Records.iter() {
		if !Origin.zone_of(&Record.name) {
			return Err(anyhow!(
				"record {} {} is outside zone {Origin}",

				Record.name,

				Record.record_type()
			));
		}

		match &Record.data {
			RData::SOA(_) if Record.name != Origin => {
				return Err(anyhow!(
					"SOA record {} is not at the apex of zone {Origin}",

					Record.name
				));
			},

			_ => {},
		}
	}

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
