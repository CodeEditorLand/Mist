//! # Tokio::TcpExchange: retry one question over DNS-over-TCP
//!
//! ## Contract
//!
//! - `Fn(<Server>, <Request>) -> Result<Message>`: connects to `<Server>` on
//!   TCP, writes the two-byte big-endian length prefix plus encoded request
//!   (`Wire::Frame`), reads the two-byte length prefix, validates it with
//!   `Wire::Length`, reads exactly that many body bytes, and parses the body
//!   with `hickory-proto`.
//! - `MUST` reject a reply whose transaction id differs, a body shorter than
//!   the DNS header, and a TCP reply that still carries the TC bit.
//! - Each connect, write, prefix read and body read is bounded by
//!   `QueryTimeout::Const`.
//!
//! ## Limits
//!
//! - One connection per fallback with no retry; a server that drops TCP is an
//!   error rather than an endless reconnect. The reply length is bounded by the
//!   two-byte frame prefix (at most `65_535` bytes).

pub(super) async fn Fn(Server:SocketAddr, Request:&Message) -> Result<Message> {
	let RequestBytes = Request.to_vec()?;

	let Framed = Wire::Frame(&RequestBytes)?;

	let mut Stream =
		match timeout(QueryTimeout::Const, TcpStream::connect(Server)).await {
			Ok(Connected) => Connected?,

			Err(_) => {
				return Err(anyhow!(
					"DNS TCP connection to {Server} timed out"
				));
			},
		};

	let _ = Stream.set_nodelay(true);

	match timeout(QueryTimeout::Const, Stream.write_all(&Framed)).await {
		Ok(Written) => Written?,

		Err(_) => {
			return Err(anyhow!("DNS TCP write to {Server} timed out"));
		},
	}

	let mut Prefix = [0u8; 2];

	match timeout(QueryTimeout::Const, Stream.read_exact(&mut Prefix)).await {
		Ok(Read) => Read?,

		Err(_) => {
			return Err(anyhow!("DNS TCP length read from {Server} timed out"));
		},
	}

	let Size = Wire::Length(Prefix)?;

	let mut Body = vec![0u8; Size];

	match timeout(QueryTimeout::Const, Stream.read_exact(&mut Body)).await {
		Ok(Read) => Read?,

		Err(_) => {
			return Err(anyhow!("DNS TCP body read from {Server} timed out"));
		},
	}

	let BodyId = Wire::Id(&Body).ok_or_else(|| {
		anyhow!(
			"DNS response over TCP from {Server} is shorter than the \
			 two-byte transaction id"
		)
	})?;

	if BodyId != Request.metadata.id {
		return Err(anyhow!(
			"DNS response over TCP has mismatched id: expected {}, got \
			 {BodyId}",
			Request.metadata.id
		));
	}

	if Wire::IsTruncated(&Body) {
		return Err(anyhow!(
			"DNS response over TCP from {Server} is still truncated"
		));
	}

	Ok(Message::from_vec(&Body)?)
}

use std::net::SocketAddr;

use anyhow::{Result, anyhow};
use hickory_proto::op::Message;
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
	time::timeout,
};

use super::{QueryTimeout, Wire};
