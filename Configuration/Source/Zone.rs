//! # Mist::Zone: the authoritative `editor.land` zone
//!
//! ## What this is
//!
//! The one zone Mist serves: `editor.land.` resolves to loopback, built from
//! the SOA/NS/A records `Zone::Record::Fn` produces and loaded into the
//! `InMemoryZoneHandler` `Zone::Authority::Fn` returns.
//!
//! ## What it refuses
//!
//! - A second zone: `Server::Build::Fn` upserts exactly this handler, so a name
//!   outside the zone is refused rather than forwarded.
//!
//! Schema index: `Zone` declares its child modules.

pub mod Authority;

pub mod Custom;

pub mod Handler;

pub mod Record;

#[cfg(test)]
mod Test {

	use hickory_proto::rr::RData;

	use super::Record;

	#[test]
	fn TestZoneCreation() {
		assert!(!Record::Fn().expect("Failed to create zone").is_empty());
	}

	#[test]
	fn TestZoneHasLoopbackRecords() {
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
}
