//! # WebSocket::Serve: the loopback listener
//!
//! ## Contract
//!
//! - `Fn(<Port>, <Secret>, <Registry>) -> Result<()>`: binds
//!   `127.0.0.1:<Port>`, emits one `land:mist:server:start` telemetry event,
//!   then loops accepting connections and submitting `Connection::Fn` per
//!   connection through `Hosted::Execution::Spawn::Detached` on the Normal
//!   lane (at most the Normal lane capacity concurrent connections; an
//!   over-capacity connection future is dropped and its stream closed).
//! - `Secret:Some` enforces upgrade-time auth (header, query parameter or
//!   subprotocol); `Secret:None` accepts every loopback connection unchecked
//!   (mechanism: `Option`).
//! - Refuses a bind failure as `Err`: it is the only error this function
//!   returns (mechanism: `Result` from `TcpListener::bind` + `?`).
//! - `MUST NOT` let a bad client kill the listener: per-connection errors are
//!   logged and the accept loop continues; an accept error warns and continues
//!   (mechanism: `match` arms).
//!
//! ## Limits
//!
//! - Never returns while serving: the accept loop runs forever and there is no
//!   shutdown path.
//! - The connection bound is the process-wide Normal lane capacity
//!   (`LAND_REACTOR_LANES_NORMAL_CAPACITY`, default 128); a saturated lane drops
//!   excess loopback connections.
//! - The telemetry event is a no-op in release or when capture is off.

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

	Secret:Option<Secret::WebSocketSecret>,

	Registry:Arc<Registry::WebSocketRegistry>,
) -> Result<()> {
	let Address = format!("127.0.0.1:{}", Port);

	let Listener = TcpListener::bind(&Address).await?;

	tracing::info!(target: "Mist::WebSocket", "server listening on {}", Address);

	// Telemetry: one `land:mist:server:start` per Mist server bind.
	// Tier inherited from the parent process (Mountain or Air, both
	// link Mist). No-op in release / when `Capture=false`.

	Common::Telemetry::Capture::Event::Typed(
		Common::Generated::TelemetrySchema::Event::MistServerStart,
		Some(vec![
			(
				Common::Generated::TelemetrySchema::Keys::Address,
				Address.as_str(),
			),
			(
				Common::Generated::TelemetrySchema::Keys::Port,
				format!("{}", Port).as_str(),
			),
		]),
	);

	loop {
		let (Stream, Peer) = M!(Take_Ok(Listener.accept().await, P, Error, {
			tracing::warn!(target: "Mist::WebSocket", "accept error: {}", Error);

			continue;
		}));

		let SecretClone = Secret.clone();

		let RegistryClone = Registry.clone();

		let _ = Hosted::Execution::Spawn::Detached(
			Hosted::Execution::Lane::ExecutionLane::Normal,
			async move {
				match Connection::Fn(Stream, SecretClone, RegistryClone).await {
					Err(Error) => {
						tracing::warn!(target: "Mist::WebSocket", "connection from {} closed with error: {}", Peer, Error);
					},
	
					Ok(_) => {},
				}
			},
		);
	}
}

use std::sync::Arc;

use anyhow::Result;
use tokio::net::TcpListener;

use super::{super::Dispatch::Registry, Connection, Secret};
