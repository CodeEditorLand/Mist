//! # Server::Serve: bind and serve
//!
//! ## What this is
//!
//! Binds `127.0.0.1:{Port}` for UDP and TCP, checks both sockets are loopback,
//! and serves the catalog until shutdown.
//!
//! ## What it refuses
//!
//! - A non-loopback bind: the requested address, the bound UDP socket and the
//!   bound TCP listener are each rejected unless loopback.
//!
//! Implementation detail: `Const` is the outgoing TCP response buffer, read by
//! `Fn` alone.

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr},
	time::Duration,
};

use anyhow::Result;
use hickory_server::Server;
use tokio::net::UdpSocket;

/// Buffer capacity for outgoing DNS TCP responses per connection.
///
/// 65 535 is the upper bound a single DNS message can reach over TCP (the
/// 16-bit length prefix cap from RFC 1035 4.2.2). Picking the cap avoids any
/// truncation for zone-transfer or large TXT responses while staying well
/// within memory for the dozen-or-so concurrent connections a local
/// `editor.land` catalog ever sees.
const Const:usize = 65_535;

pub async fn Fn(
	Catalog:hickory_server::zone_handler::Catalog,

	Port:u16,
) -> Result<()> {
	let Address:SocketAddr =
		SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), Port);

	let BindingIP = Address.ip();

	match BindingIP {
		IpAddr::V4(IP) => {
			if !IP.is_loopback() {
				return Err(anyhow::anyhow!(
					"SECURITY: DNS server attempted to bind to non-loopback \
					 address: {}. Only 127.x.x.x addresses are allowed.",
					IP
				));
			}
		},

		IpAddr::V6(IP) if IP.is_loopback() => {},

		_ => {
			return Err(anyhow::anyhow!(
				"SECURITY: DNS server attempted to bind to invalid address: \
				 {}. Only loopback addresses are allowed.",
				BindingIP
			));
		},
	}

	tracing::info!("Binding DNS server to loopback address: {}", Address);

	let UDPSocket = UdpSocket::bind(Address).await.map_err(|E| {
		anyhow::anyhow!(
			"SECURITY: Failed to bind DNS server to {}: {}.",
			Address,
			E
		)
	})?;

	let BoundAddress = UDPSocket.local_addr().map_err(|E| {
		anyhow::anyhow!(
			"SECURITY: Failed to retrieve bound socket address: {}",
			E
		)
	})?;

	if !BoundAddress.ip().is_loopback() {
		return Err(anyhow::anyhow!(
			"SECURITY: UDP socket bound to non-loopback address: {}.",
			BoundAddress.ip()
		));
	}

	let mut Server = Server::new(Catalog);

	Server.register_socket(UDPSocket);

	let TCPListener =
		tokio::net::TcpListener::bind(Address).await.map_err(|E| {
			anyhow::anyhow!(
				"SECURITY: Failed to bind TCP listener to {}: {}",
				Address,
				E
			)
		})?;

	let TCPBoundAddress = TCPListener.local_addr().map_err(|E| {
		anyhow::anyhow!(
			"SECURITY: Failed to retrieve TCP listener bound address: {}",
			E
		)
	})?;

	if !TCPBoundAddress.ip().is_loopback() {
		return Err(anyhow::anyhow!(
			"SECURITY: TCP listener bound to non-loopback address: {}.",
			TCPBoundAddress.ip()
		));
	}

	Server.register_listener(TCPListener, Duration::from_secs(5), Const);

	tracing::info!(
		"DNS server bound to loopback: UDP={}, TCP={}",
		BoundAddress,
		TCPBoundAddress
	);

	match Server.block_until_done().await {
		Ok(_) => {
			tracing::info!("DNS server shutdown gracefully");

			Ok(())
		},

		Err(E) => {
			let ErrorMessage = format!("DNS server error: {:?}", E);

			tracing::error!("{}", ErrorMessage);

			Err(anyhow::anyhow!(ErrorMessage))
		},
	}
}
