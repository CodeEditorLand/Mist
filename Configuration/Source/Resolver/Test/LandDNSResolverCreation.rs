//! # Resolver::Test::LandDNSResolverCreation: `Loopback::Struct` resolves only the in-zone names

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use reqwest::dns::Resolve;

use super::super::Loopback;

#[tokio::test]
async fn Fn() {
	let Resolver = Loopback::Struct::New(15354);

	let Addresses:Vec<_> = Resolve::resolve(&Resolver, {
		let Eliminated:reqwest::dns::Name =
			"www.editor.land".parse().unwrap();

		Eliminated
	})
	.await
	.unwrap()
	.collect();

	assert_eq!(
		Addresses,
		vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0)]
	);

	let Apex:reqwest::dns::Name = "editor.land".parse().unwrap();

	assert_eq!(Resolve::resolve(&Resolver, Apex).await.unwrap().count(), 1);

	let Outside:reqwest::dns::Name = "example.com".parse().unwrap();

	assert_eq!(
		Resolve::resolve(&Resolver, Outside).await.unwrap().count(),
		0
	);
}
