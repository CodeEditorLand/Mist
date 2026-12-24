//! # Test::BuildCatalogApi: the catalog builder succeeds

use crate::Server;

#[test]
fn Fn() {
	assert!(Server::Build::Fn().is_ok(), "Should be able to build catalog");
}
