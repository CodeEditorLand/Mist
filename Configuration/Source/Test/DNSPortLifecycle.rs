//! # Test::DNSPortLifecycle: the process-wide port cell is set once and refuses a second start

// The DNSPort OnceCell is process-wide. Keeping the three assertions
// that depend on its state in one test makes them independent of test
// execution order (Rust runs tests concurrently in one process).
#[test]
fn Fn() {

	assert_eq!(Port::Fn(), 0, "DNS_PORT must start unset");

	// The server refuses to start unless MistDNS enables it.
	unsafe {
		std::env::set_var("MistDNS", "Enabled");
	}

	// Use a non-standard port for testing.

	let port = Start::Fn(15353).expect("Failed to start DNS server");

	assert!(port >= 1024, "Port should be >= 1024");

	assert_eq!(Port::Fn(), port, "DNS_PORT should match returned port");

	// The global is set exactly once; a second start must be rejected.
	assert!(Start::Fn(15355).is_err(), "Second start should fail");
}

use crate::Function::{Port, Start};
