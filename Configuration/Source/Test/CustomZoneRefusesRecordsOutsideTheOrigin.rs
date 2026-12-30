//! # Test::CustomZoneRefusesRecordsOutsideTheOrigin: `Zone::Custom::Fn` refuses out-of-origin records and below-apex SOAs

// A zone handler must never install a record it cannot serve: a name outside
// the origin and a SOA below the apex are both refused before any insert.
#[test]
fn Fn() {

	let Origin = Name::from_ascii("example.test.").expect("an origin");

	let Soa = |At:&str| {
		Record::from_rdata(
			Name::from_ascii(At).expect("a name"),

			60,

			RData::SOA(SOA::new(
				Name::from_ascii("ns1.example.test.").expect("a primary name"),

				Name::from_ascii("hostmaster.example.test.")
					.expect("a mailbox"),

				1,

				3600,

				600,

				86400,

				60,
			)),
		)
	};

	assert!(
		Zone::Custom::Fn(
			&Origin,

			vec![
				Soa("example.test."),

				Record::from_rdata(
					Name::from_ascii("host.other.test.")
						.expect("a foreign name"),

					60,

					RData::A(A::new(127, 0, 0, 1)),
				)
			]
		)
		.is_err(),

		"a record outside the origin must be refused"
	);

	assert!(
		Zone::Custom::Fn(&Origin, vec![Soa("sub.example.test.")]).is_err(),

		"a SOA below the apex must be refused"
	);

	assert!(
		Zone::Custom::Fn(&Origin, vec![Soa("example.test.")]).is_ok(),

		"an apex SOA alone is a valid zone"
	);
}

use hickory_proto::rr::{
	Name,
	RData,
	Record,
	rdata::{A, SOA},
};

use crate::Zone;
