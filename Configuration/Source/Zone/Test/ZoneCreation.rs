//! # Zone::Test::ZoneCreation: the zone record builder returns records

use super::super::Record;

#[test]
fn Fn() {
	assert!(!Record::Fn().expect("Failed to create zone").is_empty());
}
