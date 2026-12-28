//! # Integration::SpawnLoopbackServer: spawn a live loopback DNS server
//!
//! ## Contract
//!
//! - `Fn() -> (u16, JoinHandle<anyhow::Result<()>>)`: binds `Server::Serve::Fn`
//!   on a fresh loopback port and waits until both sockets accept connections.
//!
//! ## Limits
//!
//! - Panics when the server ends early or does not become ready within 100
//!   probes; the caller must abort the returned handle.

/// Spawns `Server::Serve::Fn` on a fresh loopback port and waits until both
/// sockets accept connections.
pub(super) async fn Fn() -> (u16, tokio::task::JoinHandle<anyhow::Result<()>>) {

	let Port = FreeLoopbackPort::Fn();

	let Catalog = Server::Build::Fn().expect("Failed to build catalog");

	let Handle =
		tokio::spawn(async move { Server::Serve::Fn(Catalog, Port).await });

	let mut Ready = false;

	for _ in 0..100 {
		if Handle.is_finished() {
			let Result = Handle.await;

			panic!("loopback server ended before becoming ready: {Result:?}");
		}

		if tokio::net::TcpStream::connect(("127.0.0.1", Port)).await.is_ok() {
			Ready = true;

			break;
		}

		tokio::time::sleep(Duration::from_millis(20)).await;
	}

	if !Ready {
		Handle.abort();

		panic!("loopback server did not become ready on port {Port}");
	}

	(Port, Handle)
}

use std::time::Duration;

use Mist::Server;

use super::FreeLoopbackPort;
