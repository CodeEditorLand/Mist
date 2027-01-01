//! # WebSocket::Client: the client side of the bridge
//!
//! ## Contract
//!
//! - `WebSocketClient`: the write half of an established WebSocket, the
//!   pending-request map, the identifier counter and the closed flag; its
//!   methods live in child leaves (`Connect`, `ConnectWithSecret`, `Reconnect`,
//!   `FromStream`, `SpawnReader`, `Invoke`, `Notify`, `IsClosed`).
//! - `Connect(<Address>) -> Result<Arc<Struct>>`: dials and spawns the reader
//!   task; `ConnectWithSecret(<Address>, <Secret>) -> Result<Arc<Struct>>`
//!   dials with `X-Land-Secret` on the upgrade.
//! - `invoke(<Method>, <Params>) -> Result<Value, String>`: sends `{id, method,
//!   params}` with a fresh id and waits for the reply or the deadline;
//!   `notify(<Method>, <Params>) -> Result<(), String>` sends `{id: null,
//!   ...}`; `IsClosed() -> bool` reports the closed flag.
//! - `Reconnect(self: &Arc<Self>) -> Result<()>`: re-dials the stored address
//!   (re-sending `X-Land-Secret` when one was used), swaps the write half,
//!   clears the closed flag and spawns a fresh reader task; refuses while the
//!   connection is still open.
//! - `MUST` settle every pending request exactly once: a reply, the disconnect
//!   drain (`Err("connection closed")`), a send failure, a cancellation and a
//!   deadline each remove the entry from the shared map (mechanism:
//!   `BBTreeMap::remove` + `Result`).
//! - Refuses a call after close with
//!   `Error::WebSocketErrorEnum::ConnectionClosed`, a send failure with
//!   `Error::WebSocketErrorEnum::SendFailed`, a dropped response channel with
//!   `Error::WebSocketErrorEnum::Cancelled`, and a deadline with
//!   `Error::WebSocketErrorEnum::Timeout` naming the method, identifier and
//!   millis (mechanism: `Result<Value, String>`).
//! - `MUST NOT` outlive its request: the deadline is local to `invoke`'s
//!   future, so no timer survives a settled request (mechanism:
//!   `tokio::time::timeout` dropped with the future).
//!
//! ## Limits
//!
//! - A timed-out request may still run on the peer: a late reply is warned
//!   about and dropped.
//! - Reconnect is explicit (`Reconnect`), not automatic: a closed client stays
//!   closed until the caller reconnects or creates a new `WebSocketClient`.
//! - The reader task ignores malformed frames and frames whose `id` is not a
//!   number.

#[path = "Client/Connect.rs"]
mod Connect;

#[path = "Client/ConnectWithSecret.rs"]
mod ConnectWithSecret;

#[path = "Client/FromStream.rs"]
mod FromStream;

#[path = "Client/Invoke.rs"]
mod Invoke;

#[path = "Client/IsClosed.rs"]
mod IsClosed;

#[path = "Client/Notify.rs"]
mod Notify;

#[path = "Client/Reconnect.rs"]
mod Reconnect;

#[path = "Client/SpawnReader.rs"]
mod SpawnReader;

/// Client-side WebSocket connection.
///
/// Holds the write half of the WebSocket and a map of pending
/// requests keyed by identifier.
pub struct WebSocketClient {
	/// Write half of the WebSocket stream.
	///
	/// `connect_async` returns `WebSocketStream<MaybeTlsStream<TcpStream>>`
	/// (the TLS wrapper is a no-op when the URL is `ws://` rather than
	/// `wss://`, but the type still has to thread through).
	Sink: Arc<
		Mutex<SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, Message>>,
	>,

	/// In-flight requests keyed by request identifier.
	Pending: Pending::WebSocketPending,

	/// Counter for the next request identifier.
	NextIdentifier: AtomicU64,

	/// Set once the reader task ends.
	Closed: AtomicBool,

	/// Address this client dialled, kept for `Reconnect`.
	Address: String,

	/// Secret hex used on the upgrade (if any), kept for `Reconnect`.
	Secret: Option<String>,
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU64},
};

use futures_util::stream::SplitSink;
use tokio::{net::TcpStream, sync::Mutex};
use tokio_tungstenite::{
	MaybeTlsStream,
	WebSocketStream,
	tungstenite::Message,
};

use super::Pending;
