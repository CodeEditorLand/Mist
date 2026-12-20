//! # Server::Serve: bind and serve
//!
//! ## Contract
//!
//! - `Fn(<Catalog>, <Port>) -> Result<()>`: binds `127.0.0.1:<Port>` for UDP
//!   and TCP, checks both sockets are loopback, registers them on a hickory
//!   `Server` and awaits `block_until_done`.
//! - `MUST` refuse a non-loopback bind: the requested address, the bound UDP
//!   socket and the bound TCP listener are each rejected unless loopback
//!   (mechanism: `match` on `IpAddr` and `M!(Guard(..))` returning `Err`).
//! - Refuses bind, address and server failures as `Err` (mechanism: `Result`
//!   with `M!(Try_Anyhow(..))`).
//! - `Const`: 65 535, the outgoing TCP response buffer capacity, read by `Fn`
//!   alone.
//!
//! ## Limits
//!
//! - No shutdown handle: the function returns only when `block_until_done` ends
//!   or fails.
//! - The port is not verified free before binding: a conflict surfaces as an
//!   `Err` from `UdpSocket::bind`.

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

/// Binds `127.0.0.1:<Port>` for UDP and TCP and serves `Catalog` until the
/// server stops.
///
/// # Errors
///
/// Returns `Err` when the requested address is not loopback, when either
/// socket fails to bind or report a loopback address, or when the server
/// ends with an error.
pub async fn Fn(
	Catalog:hickory_server::zone_handler::Catalog,

	Port:u16,
) -> Result<()> {

	let Address:SocketAddr =
		SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), Port);

	let BindingIP = Address.ip();

	match BindingIP {
		IpAddr::V4(IP) => {
			M!(Guard(
				IP.is_loopback(),

				anyhow::anyhow!(
					"SECURITY: DNS server attempted to bind to non-loopback \
					 address: {}. Only 127.x.x.x addresses are allowed.",
					IP
				)
			));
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

	let UDPSocket = M!(UdpSocket::bind(Address).await
		|> Try_Anyhow("SECURITY: Failed to bind DNS server to {Address}: {}."))?;

	let BoundAddress = M!(UDPSocket.local_addr()
		|> Try_Anyhow("SECURITY: Failed to retrieve bound socket address: {}"))?;

	M!(Guard(
		BoundAddress.ip().is_loopback(),

		anyhow::anyhow!(
			"SECURITY: UDP socket bound to non-loopback address: {}.",

			BoundAddress.ip()
		)
	));

	let mut Server = Server::new(Catalog);

	Server.register_socket(UDPSocket);

	let TCPListener = M!(tokio::net::TcpListener::bind(Address).await
		|> Try_Anyhow("SECURITY: Failed to bind TCP listener to {Address}: {}"))?;

	let TCPBoundAddress = M!(TCPListener.local_addr()
	|> Try_Anyhow(
		"SECURITY: Failed to retrieve TCP listener bound address: {}"
	))?;

	M!(Guard(
		TCPBoundAddress.ip().is_loopback(),

		anyhow::anyhow!(
			"SECURITY: TCP listener bound to non-loopback address: {}.",

			TCPBoundAddress.ip()
		)
	));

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
