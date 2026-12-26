//! # Tokio::ResolveName: query the loopback DNS server over UDP
//!
//! ## Contract
//!
//! - `ResolveName(<NameText>) -> Result<Vec<SocketAddr>>`: sends an A query for
//!   `<NameText>` to `127.0.0.1:<Port>`, parses the reply with `hickory-proto`
//!   and returns the `A`/`AAAA` answers as `SocketAddr`s with port `0`.
//! - A `NoError` reply yields its addresses, `NXDomain` and `Refused` yield an
//!   empty list, and any other response code or transport/protocol failure
//!   returns `Err`.
//!
//! ## Limits
//!
//! - A-record UDP only; fixed 2 s timeout; no retry or DNSSEC validation.

impl Struct {

	/// Queries the loopback server for `NameText` and returns the resolved
	/// `A`/`AAAA` addresses with port `0`.
	///
	/// A `NoError` reply yields its addresses, `NXDomain` and `Refused` yield
	/// an empty list, and any other response code or transport/protocol
	/// failure returns `Err`.
	///
	/// # Errors
	///
	/// Returns `Err` when the name cannot be encoded, when the UDP query
	/// cannot be sent, when the server does not answer within the timeout,
	/// when the reply is malformed or mismatched, or when the server returns a
	/// response code other than `NoError`, `NXDomain` or `Refused`.
	pub async fn ResolveName(&self, NameText:&str) -> Result<Vec<SocketAddr>> {
		let Domain = if NameText.ends_with('.') {
			NameText.to_string()
		} else {
			format!("{NameText}.")
		};

		let Owner = Name::from_ascii(&Domain)?;

		let mut Request = Message::query();

		Request.add_query(Query::query(Owner, RecordType::A));

		let RequestBytes = Request.to_vec()?;

		let Server =
			SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), self.Port);

		let Socket = UdpSocket::bind(SocketAddr::new(
			IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),

			0,
		))
		.await?;

		Socket.connect(Server).await?;

		Socket.send(&RequestBytes).await?;

		let mut Buffer = [0u8; MaxResponse::Const];

		let ResponseSize = match timeout(
			QueryTimeout::Const,

			Socket.recv(&mut Buffer),
		)
		.await
		{
			Ok(Received) => Received?,

			Err(_) => {
				return Err(anyhow!(
					"DNS query for {NameText} to {Server} timed out"
				));
			},
		};

		let Response = Message::from_vec(&Buffer[..ResponseSize])?;

		if Response.metadata.id != Request.metadata.id {
			return Err(anyhow!(
				"DNS response for {NameText} has mismatched id: expected \
				 {}, got {}",
				Request.metadata.id,

				Response.metadata.id
			));
		}

		match Response.metadata.response_code {
			ResponseCode::NoError => {
				let mut Addresses = Vec::new();

				for Record in Response.answers.iter() {
					match &Record.data {
						RData::A(Address) => {
							Addresses.push(SocketAddr::new(
								IpAddr::V4(Address.0),

								0,
							));
						},

						RData::AAAA(Address) => {
							Addresses.push(SocketAddr::new(
								IpAddr::V6(Address.0),

								0,
							));
						},

						_ => {},
					}
				}

				Ok(Addresses)
			},

			ResponseCode::NXDomain | ResponseCode::Refused => Ok(Vec::new()),

			Code => {
				Err(anyhow!(
					"DNS query for {NameText} to {Server} failed: {Code:?}"
				))
			},
		}
	}
}

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use anyhow::{Result, anyhow};

use hickory_proto::{
	op::{Message, Query, ResponseCode},
	rr::{Name, RData, RecordType},
};

use tokio::{net::UdpSocket, time::timeout};

use super::{MaxResponse, QueryTimeout, Struct};
