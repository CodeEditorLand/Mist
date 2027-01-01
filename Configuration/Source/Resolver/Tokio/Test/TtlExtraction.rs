//! # Tokio::Test::TtlExtraction: the minimum answer TTL

#[test]
fn Fn() {

	let Owner = Name::from_ascii("ttl.example.test.").unwrap();

	let Alias = Name::from_ascii("alias.example.test.").unwrap();

	let mut Response = Message::response(7, OpCode::Query);

	Response.add_answer(Record::from_rdata(
		Alias.clone(),

		30,

		RData::CNAME(CNAME(Owner.clone())),
	));

	Response.add_answer(Record::from_rdata(
		Owner.clone(),

		45,

		RData::A(A::new(192, 0, 2, 1)),
	));

	Response.add_answer(Record::from_rdata(
		Owner.clone(),

		90,

		RData::A(A::new(192, 0, 2, 2)),
	));

	match Reply::Fn(&Response, &Alias).unwrap() {
		Reply::Outcome::Answer(Answer) => {
			assert_eq!(Answer.Addresses.len(), 2);

			assert_eq!(Answer.Ttl, Duration::from_secs(30));
		},

		Other => panic!("expected a TTL-bounded answer, got {Other:?}"),
	}

	let mut Direct = Message::response(9, OpCode::Query);

	Direct.add_answer(Record::from_rdata(
		Owner.clone(),

		45,

		RData::A(A::new(192, 0, 2, 1)),
	));

	Direct.add_answer(Record::from_rdata(
		Owner.clone(),

		90,

		RData::A(A::new(192, 0, 2, 2)),
	));

	match Reply::Fn(&Direct, &Owner).unwrap() {
		Reply::Outcome::Answer(Answer) => {
			assert_eq!(Answer.Addresses.len(), 2);

			assert_eq!(Answer.Ttl, Duration::from_secs(45));
		},

		Other => panic!("expected a TTL-bounded answer, got {Other:?}"),
	}

	let mut Zero = Message::response(8, OpCode::Query);

	Zero.add_answer(Record::from_rdata(
		Owner.clone(),

		0,

		RData::A(A::new(192, 0, 2, 3)),
	));

	match Reply::Fn(&Zero, &Owner).unwrap() {
		Reply::Outcome::Answer(Answer) => {
			assert_eq!(Answer.Ttl, Duration::ZERO);
		},

		Other => panic!("expected a zero-TTL answer, got {Other:?}"),
	}
}

use std::time::Duration;

use hickory_proto::{
	op::{Message, OpCode},
	rr::{
		Name,
		RData,
		Record,
		rdata::{A, CNAME},
	},
};

use super::super::Reply;
