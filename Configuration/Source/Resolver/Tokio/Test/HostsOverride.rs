//! # Tokio::Test::HostsOverride: configured hosts entries answer before any query

#[tokio::test]
async fn Fn() {

	let Resolver = ResolverTokio::New(0)
		.WithHosts("127.0.0.9 loopback.test\n2001:db8::9 v6.test\n");

	assert_eq!(
		Resolver.ResolveName("loopback.test").await.unwrap(),

		vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 9)), 0)]
	);

	assert_eq!(
		Resolver.ResolveName("LOOPBACK.TEST.").await.unwrap(),

		vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 9)), 0)]
	);

	assert_eq!(
		Resolver.ResolveName("v6.test").await.unwrap(),

		vec![SocketAddr::new(
			IpAddr::V6(Ipv6Addr::new(0x2001, 0xDB8, 0, 0, 0, 0, 0, 9)),

			0
		)]
	);
}

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use super::super::ResolverTokio;
