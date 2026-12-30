//! # Resolver::Test::EditorLandDomainDetection: the `.editor.land` suffix predicate

#[test]
fn Fn() {

	assert!("example.editor.land".ends_with(".editor.land"));

	assert!(!"example.com".ends_with(".editor.land"));
}
