//! # Mist::Zone: the authoritative `editor.land` zone
//!
//! ## Contract
//!
//! - Declares `Authority`, `Custom`, `Handler` and `Record`.
//! - The one zone Mist serves: `editor.land.` resolves to loopback, built from
//!   the SOA/NS/A records `Zone::Record::Fn` produces and loaded into the
//!   `InMemoryZoneHandler` `Zone::Authority::Fn` returns.
//! - `MUST NOT` serve a second zone: `Server::Build::Fn` upserts exactly this
//!   handler, so a name outside the zone is refused rather than forwarded
//!   (mechanism: `Catalog::lookup`).
//!
//! ## Limits
//!
//! - Nothing at this level: schema index; this file declares its child modules
//!   and holds no definition of its own; `Test` is a `#[cfg(test)]` module.
//! - `Authority` owns the `editor.land.` origin, `Custom` owns an arbitrary
//!   origin, `Handler` owns record loading and `Record` owns the record list.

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
