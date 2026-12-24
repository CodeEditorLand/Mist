//! # Test::BuildZoneApi: the zone record builder succeeds

use crate::Zone;

#[test]
fn Fn() {
	assert!(Zone::Record::Fn().is_ok(), "Should be able to build zone");
}
