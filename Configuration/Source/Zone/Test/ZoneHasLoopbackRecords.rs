//! # Zone::Test::ZoneHasLoopbackRecords: every A record resolves to loopback

#[test]
fn Fn() {

	let Zone = Record::Fn().expect("Failed to create zone");

	for Record in &Zone {
		match Record.data {
			RData::A(IP) => {
				assert_eq!(
					IP.octets()[0],

					127,

					"A record must resolve to 127.x.x.x"
				);
			},

			_ => {},
		}
	}
}

use hickory_proto::rr::RData;

use super::super::Record;
