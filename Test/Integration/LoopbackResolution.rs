//! # Integration::LoopbackResolution: every zone A record resolves to loopback

/// Test loopback resolution
#[test]
fn Fn() {

	let zone = Zone::Record::Fn().expect("Failed to create zone");

	// Check that all A records resolve to 127.x.x.x
	for record in &zone {
		match record.data {
			RData::A(ip) => {
				let octets = ip.octets();

				assert_eq!(
					octets[0], 127,

					"A record for {} should resolve to 127.x.x.x, got \
					 {}.{}.{}.{}",
					record.name, octets[0], octets[1], octets[2], octets[3]
				);
			},

			_ => {},
		}
	}

	println!("Loopback resolution verified successfully");
}

use Mist::Zone;

use hickory_proto::rr::RData;
