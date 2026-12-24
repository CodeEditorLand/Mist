//! # Resolver::Test::ResolverCreation: `Land::Fn` carries the reserved port

use super::super::Land;

#[test]
fn Fn() {
	assert_eq!(Land::Fn(15353).Port(), 15353);
}
