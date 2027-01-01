//! # Integration::ResolverQueriesLoopbackServer: the resolver answers from the live server

/// `Resolver::Land::Fn` builds a real loopback DNS client: a query to a live
/// server returns the zone's A record, an out-of-zone name returns no address,
/// and the `reqwest::dns::Resolve` adapter exposes the same answers.
#[tokio::test]
async fn Fn() {

	let (port, server) = SpawnLoopbackServer::Fn().await;

	let resolver = Resolver::Land::Fn(port);

	assert_eq!(resolver.Port(), port);

	assert_eq!(
		resolver
			.ResolveName("www.editor.land")
			.await
			.expect("www.editor.land should resolve"),

		vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0)],

		"www.editor.land must resolve to 127.0.0.1 from the live server"
	);

	let outside = resolver
		.ResolveName("example.com")
		.await
		.expect("out-of-zone query should yield an empty answer");

	assert!(
		outside.is_empty(),

		"example.com must not resolve, got {outside:?}"
	);

	let trait_addresses: Vec<_> = Resolve::resolve(&resolver, {
		let Eliminated: reqwest::dns::Name =
			"sidecar.editor.land".parse().unwrap();

		Eliminated
	})
	.await
	.expect("reqwest Resolve adapter should succeed")
	.collect();

	assert!(
		trait_addresses.iter().any(|address| address.ip().is_loopback()),

		"sidecar.editor.land must resolve to loopback through reqwest \
		 adapter, got {trait_addresses:?}"
	);

	let outside_addresses: Vec<_> = Resolve::resolve(&resolver, {
		let Eliminated: reqwest::dns::Name = "example.com".parse().unwrap();

		Eliminated
	})
	.await
	.expect("reqwest Resolve adapter should succeed for refused names")
	.collect();

	assert!(
		outside_addresses.is_empty(),

		"reqwest adapter must yield no address for example.com, got \
		 {outside_addresses:?}"
	);

	server.abort();
}

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use reqwest::dns::Resolve;

use Mist::Resolver;

use super::SpawnLoopbackServer;
