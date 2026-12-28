//! # Zone::Test::ZoneCreation: the zone record builder returns records

#[test]
fn Fn() {

	assert!(!Record::Fn().expect("Failed to create zone").is_empty());
}

use super::super::Record;
