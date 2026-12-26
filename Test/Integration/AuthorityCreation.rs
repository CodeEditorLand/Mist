//! # Integration::AuthorityCreation: the authority builder succeeds

/// Test authority creation
#[test]
fn Fn() {

	let authority = Zone::Authority::Fn();

	assert!(authority.is_ok(), "Should be able to create authority");

	let _authority = authority.expect("Authority should be created");

	println!("Authority created successfully");
}

use Mist::Zone;
