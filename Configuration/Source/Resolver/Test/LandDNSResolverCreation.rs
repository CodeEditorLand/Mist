//! # Resolver::Test::LandDNSResolverCreation: `Loopback::ResolverLoopback` resolves only the in-zone names

#[tokio::test]
async fn Fn() {
	let Resolver = Loopback::ResolverLoopback::New(15354);

	let Addresses: Vec<_> = Resolve::resolve(&Resolver, {
		let Eliminated: reqwest::dns::Name = "www.editor.land".parse().unwrap();

		Eliminated
	})
	.await
	.unwrap()
	.collect();

	assert_eq!(
		Addresses,
		vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0)]
	);

	let Apex: reqwest::dns::Name = "editor.land".parse().unwrap();

	assert_eq!(Resolve::resolve(&Resolver, Apex).await.unwrap().count(), 1);

	// DNS names are case-insensitive: mixed-case in-zone queries must still
	// short-circuit to loopback instead of leaking to the system resolver.
	let Mixed: reqwest::dns::Name = "WWW.Editor.Land".parse().unwrap();

	assert_eq!(Resolve::resolve(&Resolver, Mixed).await.unwrap().count(), 1);

	let MixedApex: reqwest::dns::Name = "Editor.Land".parse().unwrap();

	assert_eq!(
		Resolve::resolve(&Resolver, MixedApex).await.unwrap().count(),
		1
	);

	let Outside: reqwest::dns::Name = "example.com".parse().unwrap();

	assert_eq!(Resolve::resolve(&Resolver, Outside).await.unwrap().count(), 0);
}

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use reqwest::dns::Resolve;

use super::super::Loopback;
