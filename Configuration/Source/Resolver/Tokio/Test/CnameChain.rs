//! # Tokio::Test::CnameChain: in-reply CNAME following, loops and hop bound

#[test]
fn Fn() {
	let AName = Name::from_ascii("a.example.test.").unwrap();

	let BName = Name::from_ascii("b.example.test.").unwrap();

	let CName = Name::from_ascii("c.example.test.").unwrap();

	let Address = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7)), 0);

	let mut Chained = Message::response(1, OpCode::Query);

	Chained.add_answer(Record::from_rdata(
		AName.clone(),
		300,
		RData::CNAME(CNAME(BName.clone())),
	));

	Chained.add_answer(Record::from_rdata(
		BName.clone(),
		200,
		RData::CNAME(CNAME(CName.clone())),
	));

	Chained.add_answer(Record::from_rdata(
		CName.clone(),
		100,
		RData::A(A::new(192, 0, 2, 7)),
	));

	match Reply::Fn(&Chained, &AName).unwrap() {
		Reply::Outcome::Answer(Answer) => {
			assert_eq!(Answer.Addresses, vec![Address]);

			assert!(Answer.Follow.is_none());

			assert_eq!(Answer.Ttl, Duration::from_secs(100));
		},

		Other => panic!("expected the chained address, got {Other:?}"),
	}

	let mut Dangling = Message::response(2, OpCode::Query);

	Dangling.add_answer(Record::from_rdata(
		AName.clone(),
		300,
		RData::CNAME(CNAME(BName.clone())),
	));

	match Reply::Fn(&Dangling, &AName).unwrap() {
		Reply::Outcome::Answer(Answer) => {
			assert!(Answer.Addresses.is_empty());

			assert_eq!(Answer.Follow, Some(BName.clone()));
		},

		Other => panic!("expected a dangling CNAME, got {Other:?}"),
	}

	let mut Loop = Message::response(3, OpCode::Query);

	Loop.add_answer(Record::from_rdata(
		AName.clone(),
		60,
		RData::CNAME(CNAME(BName.clone())),
	));

	Loop.add_answer(Record::from_rdata(
		BName.clone(),
		60,
		RData::CNAME(CNAME(AName.clone())),
	));

	assert!(Reply::Fn(&Loop, &AName).is_err());

	let mut SelfLoop = Message::response(4, OpCode::Query);

	SelfLoop.add_answer(Record::from_rdata(
		AName.clone(),
		60,
		RData::CNAME(CNAME(AName.clone())),
	));

	assert!(Reply::Fn(&SelfLoop, &AName).is_err());

	let mut TooLong = Message::response(5, OpCode::Query);

	for Index in 0..=MaxCnameHops::Const {
		let From = Name::from_ascii(format!("n{Index}.example.test.")).unwrap();

		let To =
			Name::from_ascii(format!("n{}.example.test.", Index + 1)).unwrap();

		TooLong.add_answer(Record::from_rdata(
			From,
			60,
			RData::CNAME(CNAME(To)),
		));
	}

	let Start = Name::from_ascii("n0.example.test.").unwrap();

	assert!(Reply::Fn(&TooLong, &Start).is_err());

	let mut AtBound = Message::response(6, OpCode::Query);

	for Index in 0..MaxCnameHops::Const {
		let From = Name::from_ascii(format!("n{Index}.example.test.")).unwrap();

		let To =
			Name::from_ascii(format!("n{}.example.test.", Index + 1)).unwrap();

		AtBound.add_answer(Record::from_rdata(
			From,
			60,
			RData::CNAME(CNAME(To)),
		));
	}

	let End =
		Name::from_ascii(format!("n{}.example.test.", MaxCnameHops::Const))
			.unwrap();

	AtBound.add_answer(Record::from_rdata(
		End,
		60,
		RData::A(A::new(192, 0, 2, 7)),
	));

	match Reply::Fn(&AtBound, &Start).unwrap() {
		Reply::Outcome::Answer(Answer) => {
			assert_eq!(Answer.Addresses, vec![Address]);
		},

		Other => panic!("expected the chain at the hop bound, got {Other:?}"),
	}
}

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr},
	time::Duration,
};

use hickory_proto::{
	op::Message,
	rr::{
		Name,
		RData,
		Record,
		rdata::{A, CNAME},
	},
};

use super::super::{MaxCnameHops, Reply};
