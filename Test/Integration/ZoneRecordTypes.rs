//! # Integration::ZoneRecordTypes: the zone carries SOA, NS and A records

/// Test zone record types
#[test]
fn Fn() {

	let zone = Zone::Record::Fn().expect("Failed to create zone");

	// Check for SOA record
	let has_soa = zone.iter().any(|r| matches!(r.data, RData::SOA(_)));

	assert!(has_soa, "Zone should have SOA record");

	// Check for NS record
	let has_ns = zone.iter().any(|r| matches!(r.data, RData::NS(_)));

	assert!(has_ns, "Zone should have NS record");

	// Check for A records
	let has_a = zone.iter().any(|r| matches!(r.data, RData::A(_)));

	assert!(has_a, "Zone should have A records");

	println!("Zone record types verified successfully");
}

use Mist::Zone;

use hickory_proto::rr::RData;
