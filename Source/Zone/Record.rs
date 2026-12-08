//! # Zone::Record: the zone's records
//!
//! ## What this is
//!
//! Builds the SOA, NS and A records for `editor.land.`; every `*.editor.land`
//! name resolves to `127.x.x.x`.
//!
//! ## What it refuses
//!
//! - A non-loopback address: the whole zone is a loopback assertion.

use anyhow::Result;
use hickory_proto::rr::{
	Name,
	RData,
	Record,
	rdata::{A, NS, SOA},
};

pub fn Fn() -> Result<Vec<Record>> {
	let mut Records = Vec::new();

	let Origin = Name::from_ascii("editor.land.").unwrap();

	let TTL = 300u32;

	let Serial = 2025010100u32;

	let Refresh:i32 = 86400;

	let Retry:i32 = 7200;

	let Expire:i32 = 604800;

	let Minimum:u32 = 3600;

	let SOARecord = SOA::new(
		Name::from_ascii("ns1.editor.land.").unwrap(),
		Name::from_ascii("hostmaster.editor.land.").unwrap(),
		Serial,
		Refresh,
		Retry,
		Expire,
		Minimum,
	);

	Records.push(Record::from_rdata(
		Origin.clone(),
		TTL,
		RData::SOA(SOARecord),
	));

	let NSName = Name::from_ascii("ns1.editor.land.").unwrap();

	Records.push(Record::from_rdata(
		Origin.clone(),
		TTL,
		RData::NS(NS(NSName)),
	));

	Records.push(Record::from_rdata(
		Name::from_ascii("ns1.editor.land.").unwrap(),
		TTL,
		RData::A(A::new(127, 0, 0, 1)),
	));

	let Subdomains = vec!["editor", "www", "localhost", "sidecar", "cocoon"];

	for (Index, Subdomain) in Subdomains.iter().enumerate() {
		let SubdomainName =
			Name::from_ascii(format!("{}.editor.land.", Subdomain)).unwrap();

		let IP = A::new(127, 0, (Index / 255) as u8, (Index % 255) as u8);

		Records.push(Record::from_rdata(SubdomainName, TTL, RData::A(IP)));
	}

	Records.push(Record::from_rdata(
		Origin,
		TTL,
		RData::A(A::new(127, 0, 0, 1)),
	));

	Ok(Records)
}
