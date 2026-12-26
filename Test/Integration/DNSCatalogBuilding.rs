//! # Integration::DNSCatalogBuilding: the catalog builder succeeds

/// Test DNS catalog building
#[test]
fn Fn() {

	let catalog = Server::Build::Fn();

	assert!(catalog.is_ok(), "Should be able to build catalog");

	let _catalog = catalog.expect("Catalog should be created");

	println!("DNS catalog built successfully");
}

use Mist::Server;
