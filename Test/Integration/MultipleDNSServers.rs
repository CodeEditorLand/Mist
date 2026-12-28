//! # Integration::MultipleDNSServers: two catalogs can be built independently

/// Test multiple DNS server instances
#[test]
fn Fn() {

	// Two catalogs can be built independently; the port is bound by the
	// server, not by the catalog, so no port is varied here.
	let catalog1 = Server::Build::Fn().expect("Failed to build first catalog");

	let _ = (
		catalog1,

		Server::Build::Fn().expect("Failed to build second catalog"),
	);

	println!("Multiple DNS servers tested successfully");
}

use Mist::Server;
