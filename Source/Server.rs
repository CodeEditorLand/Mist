//! # DNS Server
//!
//! Builds and serves the private DNS catalog for CodeEditorLand.
//! Binds exclusively to loopback (`127.0.0.1`) to prevent LAN exposure.
//!
//! ## Functions
//!
//! * [`BuildCatalog`] — Constructs the DNS catalog with `editor.land` zone.
//! * [`Serve`] — Runs the async DNS server on a loopback port.
//! * [`ServeSync`] — Blocking convenience wrapper around [`Serve`].

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr},
	sync::Arc,
};

use anyhow::Result;
// hickory-server 0.26 reorganisation:
//   authority::*                       → zone_handler::*
//   authority::Authority (trait)       → zone_handler::ZoneHandler
//   authority::Catalog / ZoneType      → zone_handler::Catalog / ZoneType
//   store::in_memory::InMemoryAuthority →
// store::in_memory::InMemoryZoneHandler   server::ServerFuture
// → Server (re-exported at crate root)   InMemoryAuthority::empty(_,_,
// bool,_) → InMemoryZoneHandler::empty(_,_,AxfrPolicy,_) The behaviour is
// unchanged; only names moved.
use hickory_server::{Server, zone_handler::Catalog};
use tokio::net::UdpSocket;

/// Buffer capacity for outgoing DNS TCP responses per connection.
///
/// 65 535 is the upper bound a single DNS message can reach over TCP
/// (the 16-bit length prefix cap from RFC 1035 §4.2.2). Picking the cap
/// avoids any truncation for zone-transfer or large TXT responses while
/// staying well within memory for the dozen-or-so concurrent connections
/// a local `editor.land` catalog ever sees.
const DNS_TCP_RESPONSE_BUFFER_SIZE:usize = 65_535;

/// Builds a DNS catalog for the CodeEditorLand private network.
///
/// Creates a catalog with an authoritative zone for `editor.land` that
/// resolves all queries locally to loopback addresses.
///
/// Only `editor.land.` gets a zone handler. `Catalog::lookup` answers
/// `REFUSED` for any name without a matching handler, so this single upsert
/// is the whole forward policy: there is no upstream forwarder, and no
/// separate allowlist that could drift from it. A new resolvable or
/// forwardable domain is added here, in one place.
///
/// ## Port
///
/// Takes no port. A catalog maps zone names to handlers; the records it
/// serves are `127.0.0.1` addresses, which carry no port, so nothing in a
/// catalog can depend on one. The port that the server actually binds is
/// owned by [`Serve`] (and by `start` in the crate root), which is the only
/// place a port changes behaviour. An earlier signature accepted a port here
/// and ignored it, so callers could believe they had configured the bind.
///
/// ## Returns
///
/// A `Catalog` configured with the `editor.land` zone.
pub fn BuildCatalog() -> Result<Catalog> {
	let mut Catalog = Catalog::new();

	let EditorLandOrigin =
		hickory_proto::rr::Name::from_ascii("editor.land.").unwrap();

	// The handler comes from `Zone::EditorLandAuthority`, which loads the
	// SOA/NS/A records `Zone::EditorLandZone` builds. Building an `empty`
	// handler here instead would upsert an authority that answers every
	// in-zone name with NXDOMAIN.
	let Authority = crate::Zone::EditorLandAuthority()?;

	let EditorLandLower = hickory_proto::rr::LowerName::from(&EditorLandOrigin);

	let AuthorityArc = Arc::new(Authority);

	Catalog.upsert(EditorLandLower, vec![AuthorityArc]);

	Ok(Catalog)
}

/// Serves DNS queries on the specified loopback port (async).
///
/// Binds to `127.0.0.1:{Port}` for both UDP and TCP. Validates that the
/// socket is bound to a loopback address before accepting connections.
///
/// ## Parameters
///
/// * `Catalog` — The DNS catalog (zone configuration) to serve.
/// * `Port` — The loopback port number to bind to.
///
/// ## Returns
///
/// `Ok(())` on graceful shutdown, or an error if binding or serving fails.
///
/// ## Errors
///
/// Returns an error if the socket binds to a non-loopback address or
/// if the hickory-server runtime encounters a failure.
pub async fn Serve(Catalog:Catalog, Port:u16) -> Result<()> {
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

	// `Server` supersedes `ServerFuture`; constructor + register_* +
	// block_until_done signatures are the same so the rest of this body is
	// unchanged.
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

	Server.register_listener(
		TCPListener,
		std::time::Duration::from_secs(5),
		DNS_TCP_RESPONSE_BUFFER_SIZE,
	);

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

/// Serves DNS queries synchronously (blocking convenience wrapper).
///
/// Creates a temporary Tokio runtime and runs [`Serve`] on it. Useful for
/// threads or environments that do not manage their own async runtime.
///
/// ## Parameters
///
/// * `Catalog` — The DNS catalog (zone configuration) to serve.
/// * `Port` — The loopback port number to bind to.
///
/// ## Returns
///
/// `Ok(())` on graceful shutdown, or an error if binding or serving fails.
///
/// ## Errors
///
/// Propagates errors from [`Serve`], including binding failures and
/// non-loopback address rejections.
pub fn ServeSync(Catalog:Catalog, Port:u16) -> Result<()> {
	let Runtime = tokio::runtime::Runtime::new()?;

	Runtime.block_on(Serve(Catalog, Port))?;

	Ok(())
}

#[cfg(test)]
mod tests {

	use hickory_proto::rr::Name;

	use super::*;

	#[test]
	fn TestBuildCatalog() {
		let _Catalog = BuildCatalog().expect("Failed to build catalog");
	}

	#[test]
	fn TestSocketAddressIsLoopback() {
		let Address:SocketAddr =
			SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 5353);

		assert!(Address.ip().is_loopback());
	}
}
