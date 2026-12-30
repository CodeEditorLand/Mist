//! # Zone::Record: the zone's records
//!
//! ## Contract
//!
//! - `Fn() -> Result<Vec<Record>>`: builds the SOA, NS and A records for
//!   `editor.land.` (TTL 300, serial 2025010100, NS `ns1.editor.land.`, A
//!   records for `ns1`, `editor`, `www`, `localhost`, `sidecar`, `cocoon` and
//!   the apex).
//! - `MUST` resolve every A record to loopback: each address is `127.0.0.1` or
//!   `127.0.(Index / 255).(Index % 255)` (mechanism: literal `A::new(127, 0,
//!   ..)`).
//! - Refuses an invalid zone name as `Err` naming the text (mechanism:
//!   `Checked`/`Result`); the static host table never contains one, so a valid
//!   build still answers `Ok`.
//!
//! ## Limits
//!
//! - No DNSSEC signing: the records are plain rdata and no RRSIG or DNSKEY is
//!   produced.
//! - The zone is fixed: names and addresses are literals in `Fn`, not
//!   parameters. Host names are precomputed in `HOSTS` rather than formatted
//!   per call.

/// Builds the SOA, NS and loopback A records for `editor.land.`.
pub fn Fn() -> Result<Vec<Record>> {

	let mut Records = Vec::new();

	let Origin = Checked("editor.land.")?;

	let TTL = 300u32;

	Records.push(Record::from_rdata(
		Origin.clone(),

		TTL,

		RData::SOA(SOA::new(
			Checked("ns1.editor.land.")?,

			Checked("hostmaster.editor.land.")?,

			2025010100u32,

			{
				let Eliminated:i32 = 86400;

				Eliminated
			},

			{
				let Eliminated:i32 = 7200;

				Eliminated
			},

			{
				let Eliminated:i32 = 604800;

				Eliminated
			},

			{
				let Eliminated:u32 = 3600;

				Eliminated
			},
		)),
	));

	Records.push(Record::from_rdata(
		Origin.clone(),

		TTL,

		RData::NS(NS(Checked("ns1.editor.land.")?)),
	));

	Records.push(Record::from_rdata(
		Checked("ns1.editor.land.")?,

		TTL,

		RData::A(A::new(127, 0, 0, 1)),
	));

	for (Index, Host) in HOSTS.iter().enumerate() {
		Records.push(Record::from_rdata(
			Checked(Host)?,

			TTL,

			RData::A(A::new(127, 0, (Index / 255) as u8, (Index % 255) as u8)),
		));
	}

	Records.push(Record::from_rdata(
		Origin,

		TTL,

		RData::A(A::new(127, 0, 0, 1)),
	));

	Ok(Records)
}

/// Loopback hosts served under `editor.land.`; a static table so no host name
/// is formatted or parsed unchecked per call.
const HOSTS:&[&str] = &[
	"editor.editor.land.",

	"www.editor.land.",

	"localhost.editor.land.",

	"sidecar.editor.land.",

	"cocoon.editor.land.",
];

/// Parse a zone name with its text in the error when it is invalid.
pub(crate) fn Checked(Text:&str) -> Result<Name> {

	Name::from_ascii(Text)
		.map_err(|Error| anyhow::anyhow!("invalid zone name {Text:?}: {Error}"))
}

use anyhow::{Result, anyhow};

use hickory_proto::rr::{
	Name,
	RData,
	Record,
	rdata::{A, NS, SOA},
};
