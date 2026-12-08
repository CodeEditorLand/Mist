//! # Zone::Handler: load records into a zone handler
//!
//! ## What this is
//!
//! Builds a primary `InMemoryZoneHandler` from a flat record list. Two readers
//! (`Zone::Authority` and `Zone::Custom`) share it, so it has its own address.
//!
//! hickory-server 0.26 exposes two ways to load a handler:
//! `InMemoryZoneHandler::new`, which takes records already grouped into a
//! `BTreeMap<RrKey, RecordSet>`, and `upsert_mut`, which takes one `Record` at
//! a time. `new` calls `upsert_mut` internally, so this uses `upsert_mut` on an
//! `empty` handler: the zone functions produce a flat `Vec<Record>`, and
//! grouping it into rrsets by hand would duplicate `new`'s logic for no gain.
//!
//! ## What it refuses
//!
//! - A zone with no SOA: `new` refuses one, so the serial is read from the SOA
//!   record and its absence is an error rather than a silently empty zone.

use anyhow::{Result, anyhow};
use hickory_proto::rr::{Name, RData, Record};
use hickory_server::{
	net::runtime::TokioRuntimeProvider,
	store::in_memory::InMemoryZoneHandler,
	zone_handler::{AxfrPolicy, ZoneType},
};

pub(crate) fn Fn(
	Origin:Name,

	Records:Vec<Record>,
) -> Result<InMemoryZoneHandler<TokioRuntimeProvider>> {
	let SOASerial = Records
		.iter()
		.find_map(|Record| {
			match &Record.data {
				RData::SOA(SOA) => Some(SOA.serial),

				_ => None,
			}
		})
		.ok_or_else(|| anyhow!("zone {Origin} must carry an SOA record"))?;

	let mut Authority = InMemoryZoneHandler::<TokioRuntimeProvider>::empty(
		Origin.clone(),
		ZoneType::Primary,
		AxfrPolicy::Deny,
		None,
	);

	for Record in Records {
		let RecordName = Record.name.clone();

		let RecordType = Record.record_type();

		if !Authority.upsert_mut(Record, SOASerial) {
			return Err(anyhow!(
				"failed to insert {RecordName} {RecordType} into zone {Origin}"
			));
		}
	}

	Ok(Authority)
}
