//! # Tokio::Wire: DNS-over-TCP framing and header peeks
//!
//! ## Contract
//!
//! - `Frame(<MessageBytes>) -> Result<Vec<u8>>`: prefixes the message with its
//!   length as a big-endian `u16` (RFC 1035 section 4.2.2); refuses a message
//!   longer than `65_535` bytes.
//! - `Length(<Prefix>) -> Result<usize>`: decodes a two-byte TCP length prefix
//!   and refuses a body shorter than the 12-byte DNS header.
//! - `IsTruncated(<MessageBytes>) -> bool`: reads the TC bit (bit 1 of the
//!   third header byte) without parsing the body, so a reply whose record
//!   sections were cut is still recognised as truncated.
//! - `ID(<MessageBytes>) -> Option<u16>`: reads the transaction id from the
//!   first two header bytes; `None` for a reply shorter than two bytes.
//!
//! ## Limits
//!
//! - Header peeks only: they do not validate counts, flags or body length;
//!   `hickory-proto` parses the full message.

pub(super) fn Frame(MessageBytes:&[u8]) -> Result<Vec<u8>> {

	let Length = u16::try_from(MessageBytes.len()).map_err(|_| {
		anyhow!(
			"DNS message of {} bytes exceeds the 65535-byte TCP frame limit",

			MessageBytes.len()
		)
	})?;

	let mut Framed = Vec::with_capacity(2 + MessageBytes.len());

	Framed.extend_from_slice(&Length.to_be_bytes());

	Framed.extend_from_slice(MessageBytes);

	Ok(Framed)
}

pub(super) fn Length(Prefix:[u8; 2]) -> Result<usize> {

	let Length = usize::from(u16::from_be_bytes(Prefix));

	if Length < 12 {
		return Err(anyhow!(
			"DNS-over-TCP message length {Length} is shorter than the \
			 12-byte DNS header"
		));
	}

	Ok(Length)
}

pub(super) fn IsTruncated(MessageBytes:&[u8]) -> bool {

	MessageBytes.len() >= 3 && (MessageBytes[2] & 0x02) != 0
}

pub(super) fn ID(MessageBytes:&[u8]) -> Option<u16> {

	if MessageBytes.len() < 2 {
		None
	} else {
		Some(u16::from_be_bytes([MessageBytes[0], MessageBytes[1]]))
	}
}

use anyhow::{Result, anyhow};
