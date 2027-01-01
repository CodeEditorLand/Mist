//! # Tokio::UDPExchange: send one question over UDP with a timeout retry
//!
//! ## Contract
//!
//! - `Fn(<Server>, <Request>) -> Result<Vec<u8>>`: binds an ephemeral
//!   `127.0.0.1` UDP socket, connects it to `<Server>`, sends the encoded
//!   request and waits up to `QueryTimeout::Const` for a reply; a timeout is
//!   retried up to `MaxAttempts::Const` sends in total.
//! - Returns the raw reply bytes only after `Wire::ID` matches the request id;
//!   a short reply, mismatched id, socket error or exhausted retries is `Err`.
//!
//! ## Limits
//!
//! - Returns raw bytes without parsing so the caller can inspect the TC bit
//!   even when the record sections were cut; malformed bodies are rejected
//!   later by `Message::from_vec`. Only timeouts are retried.

pub(super) async fn Fn(
	Server: SocketAddr,

	Request: &Message,
) -> Result<Vec<u8>> {
	let RequestBytes = Request.to_vec()?;

	let Socket = UdpSocket::bind(SocketAddr::new(
		IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),
		0,
	))
	.await?;

	Socket.connect(Server).await?;

	let mut Buffer = [0u8; MaxResponse::Const];

	for _ in 0..MaxAttempts::Const {
		Socket.send(&RequestBytes).await?;

		match timeout(QueryTimeout::Const, Socket.recv(&mut Buffer)).await {
			Ok(Received) => {
				let ResponseSize = Received?;

				let ReceivedBytes = &Buffer[..ResponseSize];

				let ReceivedID = Wire::ID(ReceivedBytes).ok_or_else(|| {
					anyhow!(
						"DNS response from {Server} is shorter than the \
						 two-byte transaction id"
					)
				})?;

				if ReceivedID != Request.metadata.id {
					return Err(anyhow!(
						"DNS response has mismatched id: expected {}, \
						 got {ReceivedID}",
						Request.metadata.id
					));
				}

				return Ok(ReceivedBytes.to_vec());
			},

			Err(_) => {},
		}
	}

	Err(anyhow!(
		"DNS query to {Server} timed out after {} UDP attempts",
		MaxAttempts::Const
	))
}

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use anyhow::{Result, anyhow};
use hickory_proto::op::Message;
use tokio::{net::UdpSocket, time::timeout};

use super::{MaxAttempts, MaxResponse, QueryTimeout, Wire};
