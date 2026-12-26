//! # Integration::DNSServerLoopbackBinding: the live server binds both sockets on loopback

/// Binds a real hickory server on a loopback ephemeral port and asserts that
/// both sockets are reachable on `127.0.0.1` and that a UDP DNS query is
/// answered with the zone's loopback A record.
#[tokio::test]
async fn Fn() {

	let (port, server) = SpawnLoopbackServer::Fn().await;

	// The TCP listener must be bound on loopback at the chosen port.
	let stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
		.await
		.expect("TCP listener should accept on 127.0.0.1");

	let peer = stream.peer_addr().expect("TCP peer address");

	assert!(
		peer.ip().is_loopback(),

		"TCP listener must be bound on loopback, got {peer}"
	);

	assert_eq!(peer.port(), port);

	// The UDP socket must answer a real DNS query on the same loopback port.
	let resolver = Resolver::Land::Fn(port);

	let addresses = resolver
		.ResolveName("www.editor.land")
		.await
		.expect("UDP query to loopback server should be answered");

	assert!(
		addresses.iter().any(|address| address.ip().is_loopback()),

		"www.editor.land must resolve to loopback, got {addresses:?}"
	);

	drop(stream);

	server.abort();
}

use Mist::Resolver;

use super::SpawnLoopbackServer;
