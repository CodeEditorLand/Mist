//! # Tokio::Exchange: one question over UDP with TCP fallback
//!
//! ## Contract
//!
//! - `Exchange(&self, <Question>, <Kind>) -> Result<Message>`: builds a
//!   `hickory-proto` query for `127.0.0.1:<Port>`, sends it through
//!   `UDPExchange::Fn` (one retry on timeout), and when the received header has
//!   the TC bit set (`Wire::IsTruncated`) sends the same request through
//!   `TCPExchange::Fn` to the same loopback address and port.
//! - Returns the parsed reply whose transaction id matches the request;
//!   malformed replies, mismatched ids and transport failures are `Err`.
//!
//! ## Limits
//!
//! - No DNSSEC OK bit or any other EDNS0 option is added; the query is a plain
//!   recursive-desired `hickory-proto` query. Response-code interpretation
//!   belongs to `Reply::Fn` / `ResolveRecords`.

impl ResolverTokio {

	/// Sends one question to the loopback server, falling back to TCP when
	/// the UDP reply is truncated.
	pub(super) async fn Exchange(
		&self,

		Question:&Name,

		Kind:RecordType,
	) -> Result<Message> {
		let mut Request = Message::query();

		Request.add_query(Query::query(Question.clone(), Kind));

		let Server =
			SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), self.Port);

		let ReplyBytes = UDPExchange::Fn(Server, &Request).await?;

		if Wire::IsTruncated(&ReplyBytes) {
			return TCPExchange::Fn(Server, &Request).await;
		}

		let Response = Message::from_vec(&ReplyBytes)?;

		if Response.metadata.id != Request.metadata.id {
			return Err(anyhow!(
				"DNS response has mismatched id: expected {}, got {}",

				Request.metadata.id,

				Response.metadata.id
			));
		}

		Ok(Response)
	}
}

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use anyhow::{Result, anyhow};

use hickory_proto::{
	op::{Message, Query},
	rr::{Name, RecordType},
};

use super::{ResolverTokio, TCPExchange, UDPExchange, Wire};
