//! # Tokio::Test::ResponseCodes: response-code classification

#[test]
fn Fn() {
	let Name = Name::from_ascii("missing.example.test.").unwrap();

	let NxDomain = Message::error_msg(1, OpCode::Query, ResponseCode::NXDomain);

	assert!(matches!(
		Reply::Fn(&NxDomain, &Name).unwrap(),
		Reply::Outcome::NxDomain
	));

	let Refused = Message::error_msg(2, OpCode::Query, ResponseCode::Refused);

	assert!(matches!(
		Reply::Fn(&Refused, &Name).unwrap(),
		Reply::Outcome::Refused
	));

	let ServFail = Message::error_msg(3, OpCode::Query, ResponseCode::ServFail);

	assert!(Reply::Fn(&ServFail, &Name).is_err());

	let mut Empty = Message::response(4, OpCode::Query);

	Empty.add_query(Query::query(Name.clone(), RecordType::A));

	match Reply::Fn(&Empty, &Name).unwrap() {
		Reply::Outcome::Answer(Answer) => {
			assert!(Answer.Addresses.is_empty());

			assert!(Answer.Follow.is_none());

			assert_eq!(Answer.Ttl, Duration::ZERO);
		},

		Other => panic!("expected an empty NoError answer, got {Other:?}"),
	}
}

use std::time::Duration;

use hickory_proto::{
	op::{Message, OpCode, Query, ResponseCode},
	rr::{Name, RecordType},
};

use super::super::Reply;
