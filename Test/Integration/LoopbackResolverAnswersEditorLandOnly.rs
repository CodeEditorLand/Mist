//! # Integration::LoopbackResolverAnswersEditorLandOnly: the loopback resolver short-circuits only the zone

/// `Resolver::Loopback::ResolverLoopback` is the in-zone short-circuit: it answers
/// `editor.land` and `*.editor.land` with `127.0.0.1:0` and yields no address
/// for every other name, including lookalikes.
#[tokio::test]
async fn Fn() {

	let resolver = Resolver::Loopback::ResolverLoopback::New(15401);

	for in_zone in ["editor.land", "www.editor.land", "sidecar.editor.land"] {
		let addresses: Vec<_> = Resolve::resolve(&resolver, {
			let Eliminated: reqwest::dns::Name = in_zone.parse().unwrap();

			Eliminated
		})
		.await
		.expect("in-zone resolution should succeed")
		.collect();

		assert_eq!(
			addresses,

			vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 0)],

			"{in_zone} must resolve to 127.0.0.1:0"
		);
	}

	for outside in ["example.com", "editor.land.example.com", "noteditor.land"]
	{
		let addresses: Vec<_> = Resolve::resolve(&resolver, {
			let Eliminated: reqwest::dns::Name = outside.parse().unwrap();

			Eliminated
		})
		.await
		.expect("out-of-zone resolution should succeed with no address")
		.collect();

		assert!(
			addresses.is_empty(),

			"{outside} must yield no address, got {addresses:?}"
		);
	}
}

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use reqwest::dns::Resolve;

use Mist::Resolver;
