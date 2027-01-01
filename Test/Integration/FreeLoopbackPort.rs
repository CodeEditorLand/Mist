//! # Integration::FreeLoopbackPort: find a loopback port free for UDP and TCP
//!
//! ## Contract
//!
//! - `Fn() -> u16`: probes up to 64 ephemeral UDP binds and returns the first
//!   port a TCP listener can also bind.
//!
//! ## Limits
//!
//! - The returned port is not held open; a concurrent test could claim it.

/// Finds a loopback port free for both UDP and TCP.
pub(super) fn Fn() -> u16 {

	for _ in 0..64 {
		let UDP = std::net::UdpSocket::bind(("127.0.0.1", 0))
			.expect("Failed to reserve a loopback UDP port");

		let Port = UDP.local_addr().expect("UDP local address").port();

		if let Ok(TCP) = std::net::TcpListener::bind(("127.0.0.1", Port)) {
			drop(TCP);

			drop(UDP);

			return Port;
		}
	}

	panic!("Could not find a loopback port free for UDP and TCP");
}
