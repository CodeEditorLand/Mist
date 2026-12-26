//! # Resolver::Test::ResolverCreation: `Land::Fn` carries the reserved port

#[test]
fn Fn() {

	assert_eq!(Land::Fn(15353).Port(), 15353);
}

use super::super::Land;
