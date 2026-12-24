//! # Server::Test::BuildCatalog: the catalog builder succeeds

use crate::Server;

#[test]
fn Fn() {
	let _Catalog = Server::Build::Fn().expect("Failed to build catalog");
}
