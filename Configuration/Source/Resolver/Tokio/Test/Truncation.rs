//! # Tokio::Test::Truncation: the TC bit survives the wire

#[test]
fn Fn() {
	let Owner = Name::from_ascii("big.example.test.").unwrap();

	let mut Full = Message::response(0x4321, OpCode::Query);

	Full.add_query(Query::query(Owner.clone(), RecordType::A));

	for Index in 0..8u8 {
		Full.add_answer(Record::from_rdata(
			Owner.clone(),
			60,
			RData::A(A::new(192, 0, 2, Index)),
		));
	}

	let FullBytes = Full.to_vec().unwrap();

	assert!(!Wire::IsTruncated(&FullBytes));

	let ParsedFull = Message::from_vec(&FullBytes).unwrap();

	assert!(!ParsedFull.metadata.truncation);

	let Truncated = Full.truncate();

	assert!(Truncated.metadata.truncation);

	assert!(Truncated.answers.is_empty());

	let TruncatedBytes = Truncated.to_vec().unwrap();

	assert!(Wire::IsTruncated(&TruncatedBytes));

	assert!(Wire::IsTruncated(&TruncatedBytes[..3]));

	let ParsedTruncated = Message::from_vec(&TruncatedBytes).unwrap();

	assert!(ParsedTruncated.metadata.truncation);

	assert_eq!(ParsedTruncated.metadata.id, 0x4321);

	assert!(ParsedTruncated.answers.is_empty());
}

use hickory_proto::{
	op::{Message, OpCode, Query},
	rr::{Name, RData, Record, RecordType, rdata::A},
};

use super::super::Wire;
