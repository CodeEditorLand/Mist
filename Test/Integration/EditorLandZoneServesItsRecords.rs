//! # Integration::EditorLandZoneServesItsRecords: the catalog handler serves the zone records

/// The catalog's handler must serve the records `Zone::Record::Fn` builds.
///
/// A handler built without its records answers every in-zone query with an
/// empty answer. This drives the same `Catalog::find` path the refusal test
/// uses, then asks the handler for a name the zone function defines and
/// requires a record back.
#[tokio::test]
async fn Fn() {

	let catalog = Server::Build::Fn().expect("Failed to build catalog");

	let name = LowerName::from(Name::from_ascii("www.editor.land.").unwrap());

	let handlers =
		catalog.find(&name).expect("www.editor.land. must have a zone handler");

	let handler = handlers.first().expect("the zone must have a handler");

	let records = match handler
		.lookup(&name, RecordType::A, None, LookupOptions::default())
		.await
	{
		LookupControlFlow::Continue(Ok(records)) => records,

		LookupControlFlow::Continue(Err(error)) => {
			panic!("lookup for www.editor.land. failed: {error}")
		},

		LookupControlFlow::Break(Err(error)) => {
			panic!("lookup for www.editor.land. failed: {error}")
		},

		LookupControlFlow::Break(Ok(_)) => {
			panic!("unexpected Break with an answer")
		},

		LookupControlFlow::Skip => {
			panic!("the editor.land zone skipped the query")
		},
	};

	assert!(
		!records.is_empty(),

		"www.editor.land. A must be served by the zone, got an empty answer"
	);

	let addresses: Vec<_> = records
		.iter()
		.filter_map(|record| {
			match record.data {
				RData::A(ip) => Some(ip.octets()),
				_ => None,
			}
		})
		.collect();

	assert!(
		!addresses.is_empty(),

		"the answer must contain an A record for www.editor.land."
	);

	for octets in addresses {
		assert_eq!(
			octets[0], 127,

			"www.editor.land. must resolve to a loopback address, got \
			 {}.{}.{}.{}",
			octets[0], octets[1], octets[2], octets[3]
		);
	}
}

use Mist::Server;

use hickory_proto::rr::{LowerName, Name, RData, RecordType};

use hickory_server::zone_handler::{
	LookupControlFlow,
	LookupOptions,
	ZoneHandler,
};
