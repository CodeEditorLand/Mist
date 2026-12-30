//! # Integration::NoForwardAllowlistClaim: no inert forward allowlist is documented

/// Guards against re-introducing an inert forward policy.
///
/// Mist has no forwarder: nothing queries an upstream resolver, so a list of
/// "domains that may be forwarded" would have no consumer and would silently
/// do nothing when edited. `ForwardSecurity.rs` must therefore document the
/// refusal it actually gets from the catalog, not an allowlist.
///
/// If forwarding is ever implemented, replace this test with one that drives
/// the real forwarder rather than deleting the guard.
#[test]
fn Fn() {

	let source = include_str!("../../Configuration/Source/ForwardSecurity.rs");

	assert!(
		!source.contains("DefaultForwardAllowlist"),

		"ForwardSecurity.rs must not expose a forward allowlist that nothing \
		 consumes"
	);

	assert!(
		!source.to_lowercase().contains("forward to upstream"),

		"ForwardSecurity.rs must not claim upstream forwarding, which Mist \
		 does not implement"
	);

	assert!(
		source.contains("REFUSED"),

		"ForwardSecurity.rs must document the refusal the catalog actually \
		 returns"
	);
}
