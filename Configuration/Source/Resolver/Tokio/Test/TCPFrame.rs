//! # Tokio::Test::TCPFrame: big-endian two-byte framing and length guards

#[test]
fn Fn() {

	let Body = [
		0x12u8, 0x34, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,

		0x00,
	];

	let Framed = Wire::Frame(&Body).unwrap();

	assert_eq!(Framed[0], 0x00);

	assert_eq!(Framed[1], 0x0C);

	assert_eq!(&Framed[2..], &Body);

	assert_eq!(Wire::Length([Framed[0], Framed[1]]).unwrap(), 12);

	assert!(Wire::Length([0x00, 0x0B]).is_err());

	assert!(Wire::Length([0x00, 0x00]).is_err());

	assert_eq!(Wire::Length([0xFF, 0xFF]).unwrap(), 65_535);

	assert!(Wire::Frame(&vec![0u8; 65_536]).is_err());

	assert_eq!(Wire::Frame(&vec![0u8; 65_535]).unwrap().len(), 65_537);

	assert_eq!(Wire::ID(&[]), None);

	assert_eq!(Wire::ID(&[0x12]), None);

	assert_eq!(Wire::ID(&Body), Some(0x1234));

	assert!(!Wire::IsTruncated(&[]));

	assert!(!Wire::IsTruncated(&[0, 0, 0x80]));

	assert!(Wire::IsTruncated(&[0, 0, 0x02]));

	assert!(Wire::IsTruncated(&[0, 0, 0x82]));
}

use super::super::Wire;
