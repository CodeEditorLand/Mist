//! # Tokio::Test::DNSPacket: A/AAAA/CNAME/NS/SOA packet round trip

#[test]
fn Fn() {

	let Alias = Name::from_ascii("alias.example.test.").unwrap();

	let Canonical = Name::from_ascii("www.example.test.").unwrap();

	let Zone = Name::from_ascii("example.test.").unwrap();

	let Nameserver = Name::from_ascii("ns1.example.test.").unwrap();

	let Hostmaster = Name::from_ascii("hostmaster.example.test.").unwrap();

	let mut Response = Message::response(0x1234, OpCode::Query);

	Response.add_query(Query::query(Alias.clone(), RecordType::A));

	Response.add_answer(Record::from_rdata(
		Alias.clone(),

		120,

		RData::CNAME(CNAME(Canonical.clone())),
	));

	Response.add_answer(Record::from_rdata(
		Canonical.clone(),

		60,

		RData::A(A::new(192, 0, 2, 1)),
	));

	Response.add_answer(Record::from_rdata(
		Canonical.clone(),

		60,

		RData::AAAA(AAAA(Ipv6Addr::new(0x2001, 0xDB8, 0, 0, 0, 0, 0, 1))),
	));

	Response.add_answer(Record::from_rdata(
		Zone.clone(),

		300,

		RData::NS(NS(Nameserver.clone())),
	));

	Response.add_answer(Record::from_rdata(
		Zone.clone(),

		300,

		RData::SOA(SOA::new(
			Nameserver.clone(),

			Hostmaster.clone(),

			2025010100,

			86400,

			7200,

			604800,

			3600,
		)),
	));

	let Bytes = Response.to_vec().unwrap();

	let Parsed = Message::from_vec(&Bytes).unwrap();

	assert_eq!(Parsed.metadata.id, 0x1234);

	assert_eq!(Parsed.metadata.response_code, ResponseCode::NoError);

	assert_eq!(Parsed.answers.len(), 5);

	assert_eq!(Parsed.answers[0].record_type(), RecordType::CNAME);

	assert_eq!(Parsed.answers[1].record_type(), RecordType::A);

	assert_eq!(Parsed.answers[2].record_type(), RecordType::AAAA);

	assert_eq!(Parsed.answers[3].record_type(), RecordType::NS);

	assert_eq!(Parsed.answers[4].record_type(), RecordType::SOA);

	assert_eq!(Parsed.answers[1].ttl(), 60);

	match &Parsed.answers[3].data {
		RData::NS(Target) => assert_eq!(Target.0, Nameserver),

		Other => panic!("expected NS, got {Other:?}"),
	}

	match &Parsed.answers[4].data {
		RData::SOA(Soa) => {
			assert_eq!(Soa.mname, Nameserver);

			assert_eq!(Soa.rname, Hostmaster);

			assert_eq!(Soa.serial, 2025010100);

			assert_eq!(Soa.minimum, 3600);
		},

		Other => panic!("expected SOA, got {Other:?}"),
	}

	match Reply::Fn(&Parsed, &Alias).unwrap() {
		Reply::Outcome::Answer(Answer) => {
			assert_eq!(
				Answer.Addresses,

				vec![
					SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 0),

					SocketAddr::new(
						IpAddr::V6(Ipv6Addr::new(
							0x2001, 0xDB8, 0, 0, 0, 0, 0, 1
						)),

						0
					),
				]
			);

			assert!(Answer.Follow.is_none());

			assert_eq!(Answer.Ttl, Duration::from_secs(60));
		},

		Other => panic!("expected a NoError answer, got {Other:?}"),
	}
}

use std::{
	net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
	time::Duration,
};

use hickory_proto::{
	op::{Message, OpCode, Query, ResponseCode},
	rr::{
		Name,
		RData,
		Record,
		RecordType,
		rdata::{A, AAAA, CNAME, NS, SOA},
	},
};

use super::super::Reply;
