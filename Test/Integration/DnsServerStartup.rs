//! # Integration::DnsServerStartup: the started server binds and serves the zone
//!
//! ## Contract
//!
//! - `Function::Start::Fn` sets `Function::Port::Fn`, resolves
//!   `www.editor.land` to loopback through `Resolver::Land::Fn`, and leaves
//!   out-of-zone names empty.
//!
//! ## Limits
//!
//! - Calls `Function::Start::Fn` once because the port cell is process-wide.

use std::time::Duration;

use Mist::Function::{Port, Start};
use Mist::Resolver;

/// Test DNS server startup
#[tokio::test]
async fn Fn() {
	// The server refuses to start unless MistDNS enables it.
	unsafe {
		std::env::set_var("MistDNS", "Enabled");
	}

	// Start DNS server, preferring port 15353
	let port = Start::Fn(15353).expect("Failed to start DNS server");

	// Port is only set once start has bound the server
	assert_eq!(Port::Fn(), port);

	// Verify port is in valid range
	assert!(port >= 1024, "Port should be >= 1024");

	// Let the background server task run briefly
	tokio::time::sleep(Duration::from_millis(100)).await;

	// A real query through the loopback resolver proves the server is bound
	// on 127.0.0.1 and serving the editor.land zone.
	let resolver = Resolver::Land::Fn(port);

	let addresses = resolver
		.ResolveName("www.editor.land")
		.await
		.expect("www.editor.land should resolve through the started server");

	assert!(
		addresses.iter().any(|address| address.ip().is_loopback()),
		"www.editor.land must resolve to a loopback address, got {addresses:?}"
	);

	let outside = resolver
		.ResolveName("example.com")
		.await
		.expect("out-of-zone query should yield an empty answer, not fail");

	assert!(
		outside.is_empty(),
		"example.com must not resolve through the editor.land server, got {outside:?}"
	);

	println!("DNS server started successfully on port {}", port);
}
