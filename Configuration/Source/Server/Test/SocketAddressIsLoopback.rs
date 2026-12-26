//! # Server::Test::SocketAddressIsLoopback: a loopback socket address reports loopback

#[test]
fn Fn() {

	let Address:SocketAddr =
		SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 5353);

	assert!(Address.ip().is_loopback());
}

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
