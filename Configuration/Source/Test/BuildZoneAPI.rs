//! # Test::BuildZoneAPI: the zone record builder succeeds

#[test]
fn Fn() {

	assert!(Zone::Record::Fn().is_ok(), "Should be able to build zone");
}

use crate::Zone;
