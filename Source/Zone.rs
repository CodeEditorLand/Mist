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
//! - A second zone: `Server::BuildCatalog` upserts exactly this handler, so a
//!   name outside the zone is refused rather than forwarded.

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
		let Zone = Record::Fn().expect("Failed to create zone");

		assert!(!Zone.is_empty());
	}

	#[test]
	fn TestZoneHasLoopbackRecords() {
		let Zone = Record::Fn().expect("Failed to create zone");

		for Record in &Zone {
			if let RData::A(IP) = Record.data {
				assert_eq!(
					IP.octets()[0],
					127,
					"A record must resolve to 127.x.x.x"
				);
			}
		}
	}
}
