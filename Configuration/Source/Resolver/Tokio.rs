//! # Resolver::Tokio: the loopback DNS client resolver
//!
//! ## Contract
//!
//! - `Struct` holds the port of Mist's own DNS server on `127.0.0.1` and
//!   implements `reqwest::dns::Resolve`.
//! - `New(<Port>) -> Struct`: builds a resolver that queries `127.0.0.1:<Port>`
//!   over UDP.
//! - `ResolveName(<Name>) -> Result<Vec<SocketAddr>>`: sends an A query for
//!   `<Name>` to the loopback server, parses the reply with `hickory-proto` and
//!   returns the `A`/`AAAA` answers as `SocketAddr`s with port `0`.
//! - `resolve(<Name>) -> Resolving`: `reqwest::dns::Resolve` adapter over
//!   `ResolveName`; `NoError` yields its addresses, `NXDomain`/`Refused` yield
//!   an empty iterator so `reqwest` can fall through to system resolution, and
//!   transport or server failures are returned as errors.
//! - `MUST NOT` contact any address other than `127.0.0.1:<Port>`: the socket
//!   connects to the loopback address built in `ResolveName` (mechanism:
//!   `SocketAddr::new` + `UdpSocket::connect`).
//!
//! ## Limits
//!
//! - Queries are A-record UDP only: no AAAA/ANY lookup, no TCP fallback for a
//!   truncated reply, no retry, and no DNSSEC validation is performed here.
//! - The timeout is a fixed 2 seconds; a slow or unreachable server surfaces as
//!   an error rather than an empty answer.

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr},
	time::Duration,
};

use anyhow::{Result, anyhow};

use hickory_proto::{
	op::{Message, Query, ResponseCode},
	rr::{Name, RData, RecordType},
};

use tokio::{net::UdpSocket, time::timeout};

/// Maximum DNS message size accepted from the loopback server.
const MaxResponse:usize = 4096;

/// Fixed UDP query timeout.
const QueryTimeout:Duration = Duration::from_secs(2);

/// Loopback DNS resolver targeting Mist's own server on `127.0.0.1:<Port>`.
#[derive(Clone, Debug)]
pub struct Struct {

	/// Port Mist's DNS server is listening on.
	Port:u16,
}

impl Struct {

	/// Builds a resolver for the loopback DNS server on `Port`.
	pub fn New(Port:u16) -> Self { Self { Port } }

	/// Returns the loopback DNS server port this resolver queries.
	pub fn Port(&self) -> u16 { self.Port }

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

		let mut Buffer = [0u8; MaxResponse];

		let ResponseSize =
			match timeout(QueryTimeout, Socket.recv(&mut Buffer)).await {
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

impl reqwest::dns::Resolve for Struct {

	/// Resolves `Name` through the loopback DNS server.
	fn resolve(&self, Name:reqwest::dns::Name) -> reqwest::dns::Resolving {
		let NameString = Name.as_str().to_string();

		let Resolver = self.clone();

		Box::pin(async move {
			match Resolver.ResolveName(&NameString).await {
				Ok(Addresses) => {
					Ok(Box::new(Addresses.into_iter())
						as Box<dyn Iterator<Item = SocketAddr> + Send>)
				},

				Err(Error) => Err(format!("{Error:#}").into()),
			}
		})
	}
}
