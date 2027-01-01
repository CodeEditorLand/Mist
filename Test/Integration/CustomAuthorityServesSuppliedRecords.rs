//! # Integration::CustomAuthorityServesSuppliedRecords: `Zone::Custom::Fn` serves the supplied records

/// `Zone::Custom::Fn` must serve the record set its caller supplies.
///
/// A handler that ignored its records parameter would return an empty
/// authority. This builds an unrelated origin (`example.test.`) and requires
/// the supplied name to answer.
#[tokio::test]
async fn Fn() {

	let origin = Name::from_ascii("example.test.").unwrap();

	let supplied = vec![
		Record::from_rdata(
			origin.clone(),

			60,

			RData::SOA(SOA::new(
				Name::from_ascii("ns1.example.test.").unwrap(),

				Name::from_ascii("hostmaster.example.test.").unwrap(),

				1,

				3600,

				600,

				86400,

				60,
			)),
		),

		Record::from_rdata(
			Name::from_ascii("host.example.test.").unwrap(),

			60,

			RData::A(A::new(10, 0, 0, 7)),
		),
	];

	let authority = Zone::Custom::Fn(&origin, supplied)
		.expect("Failed to build custom authority");

	let name = LowerName::from(Name::from_ascii("host.example.test.").unwrap());

	let records = match authority
		.lookup(&name, RecordType::A, None, LookupOptions::default())
		.await
	{
		LookupControlFlow::Continue(Ok(records)) => records,

		LookupControlFlow::Continue(Err(error)) => {
			panic!("lookup for host.example.test. failed: {error}")
		},

		LookupControlFlow::Break(Err(error)) => {
			panic!("lookup for host.example.test. failed: {error}")
		},

		LookupControlFlow::Break(Ok(_)) => {
			panic!("unexpected Break with an answer")
		},

		LookupControlFlow::Skip => panic!("the custom zone skipped the query"),
	};

	let addresses: Vec<_> = records
		.iter()
		.filter_map(|record| {
			match record.data {
				RData::A(ip) => Some(ip.octets()),
				_ => None,
			}
		})
		.collect();

	assert_eq!(
		addresses,

		vec![[10, 0, 0, 7]],

		"CustomAuthority must serve the A record its caller supplied"
	);
}

use Mist::Zone;

use hickory_proto::rr::{
	LowerName,
	Name,
	RData,
	Record,
	RecordType,
	rdata::{A, SOA},
};

use hickory_server::zone_handler::{
	LookupControlFlow,
	LookupOptions,
	ZoneHandler,
};
