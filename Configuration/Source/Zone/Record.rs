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
//! - Refuses nothing at runtime: returns `Ok` unconditionally; every
//!   `Name::from_ascii` unwraps a fixed literal (mechanism: `unwrap` on
//!   constants).
//!
//! ## Limits
//!
//! - No DNSSEC signing: the records are plain rdata and no RRSIG or DNSKEY is
//!   produced.
//! - The zone is fixed: names and addresses are literals in `Fn`, not
//!   parameters.

use anyhow::Result;

use hickory_proto::rr::{
	Name,
	RData,
	Record,
	rdata::{A, NS, SOA},
};

/// Builds the SOA, NS and loopback A records for `editor.land.`.
pub fn Fn() -> Result<Vec<Record>> {

	let mut Records = Vec::new();

	let Origin = Name::from_ascii("editor.land.").unwrap();

	let TTL = 300u32;

	Records.push(Record::from_rdata(
		Origin.clone(),

		TTL,

		RData::SOA(SOA::new(
			Name::from_ascii("ns1.editor.land.").unwrap(),

			Name::from_ascii("hostmaster.editor.land.").unwrap(),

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

		RData::NS(NS(Name::from_ascii("ns1.editor.land.").unwrap())),
	));

	Records.push(Record::from_rdata(
		Name::from_ascii("ns1.editor.land.").unwrap(),

		TTL,

		RData::A(A::new(127, 0, 0, 1)),
	));

	let Subdomains = vec!["editor", "www", "localhost", "sidecar", "cocoon"];

	for (Index, Subdomain) in Subdomains.iter().enumerate() {
		Records.push(Record::from_rdata(
			Name::from_ascii(format!("{}.editor.land.", Subdomain)).unwrap(),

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
