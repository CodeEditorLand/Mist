//! # Integration::ZoneCreation: the zone record builder succeeds

/// Test zone creation
#[test]
fn Fn() {

	let zone = Zone::Record::Fn();

	assert!(zone.is_ok(), "Should be able to create zone");

	let zone_records = zone.expect("Zone should be created");

	assert!(!zone_records.is_empty(), "Zone should contain records");

	println!("Zone created successfully with {} records", zone_records.len());
}

use Mist::Zone;
