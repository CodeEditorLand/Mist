//! # Test::BuildCatalogAPI: the catalog builder succeeds

#[test]
fn Fn() {

	assert!(Server::Build::Fn().is_ok(), "Should be able to build catalog");
}

use crate::Server;
