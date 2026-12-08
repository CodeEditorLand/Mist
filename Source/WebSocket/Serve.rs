//! # WebSocket::Serve: the loopback listener
//!
//! ## What this is
//!
//! Binds `127.0.0.1:<Port>` and spawns a task per accepted connection. Emits
//! one `land:mist:server:start` telemetry event per bind.
//!
//! ## What it refuses
//!
//! - A bind failure that is swallowed: it is the only error this returns.
//! - A bad client that kills the listener: per-connection errors are logged and
//!   the loop keeps accepting.

use std::sync::Arc;

use anyhow::Result;
use tokio::net::TcpListener;

use super::{Connection, Registry, Secret};

/// Runs a WebSocket server on `127.0.0.1:<port>`. Loops forever
/// accepting connections; spawns a task per connection.
///
/// `Secret:Some(_)` enforces upgrade-time auth (header, query
/// parameter, or subprotocol - see the module docs); `Secret:None`
/// accepts every loopback connection unchecked.
///
/// # Parameters
///
/// * `Port` - The local port to bind the WebSocket listener to.
/// * `Secret` - Optional shared secret for upgrade-time authentication.
/// * `Registry` - The method dispatch table for JSON-RPC handlers.
///
/// # Returns
///
/// `Err` only on bind failure; per-connection errors are logged but
/// never propagated (a single bad client must not kill the listener).
pub async fn Fn(
	Port:u16,

	Secret:Option<Secret::Struct>,

	Registry:Arc<Registry::Struct>,
) -> Result<()> {
	let Address = format!("127.0.0.1:{}", Port);

	let Listener = TcpListener::bind(&Address).await?;

	tracing::info!(target: "Mist::WebSocket", "server listening on {}", Address);

	// Telemetry: one `land:mist:server:start` per Mist server bind.
	// Tier inherited from the parent process (Mountain or Air, both
	// link Mist). No-op in release / when `Capture=false`.
	let PortStr = format!("{}", Port);

	CommonLibrary::Telemetry::Capture::Event::Fn(
		"land:mist:server:start",
		Some(vec![("address", Address.as_str()), ("port", PortStr.as_str())]),
	);

	loop {
		let (Stream, Peer) = match Listener.accept().await {
			Ok(P) => P,

			Err(Error) => {
				tracing::warn!(target: "Mist::WebSocket", "accept error: {}", Error);

				continue;
			},
		};

		let SecretClone = Secret.clone();

		let RegistryClone = Registry.clone();

		tokio::spawn(async move {
			match Connection::Fn(Stream, SecretClone, RegistryClone).await {
				Err(Error) => {
					tracing::warn!(target: "Mist::WebSocket", "connection from {} closed with error: {}", Peer, Error);
				},

				Ok(_) => {},
			}
		});
	}
}
