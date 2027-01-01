//! # Client::FromStream: wrap an established WebSocket stream
//!
//! ## Contract
//!
//! - `FromStream(<Stream>, <Address>, <Secret>) -> Arc<Struct>`: splits the
//!   stream, spawns the reader task and wires the pending-request map.
//!
//! ## Limits
//!
//! - Private helper used by `Connect` and `ConnectWithSecret`; it does not dial
//!   anything.

impl WebSocketClient {
	/// Wraps an established WebSocket stream in a `Struct`: splits the
	/// stream, spawns the reader task, and wires the pending-request
	/// map.
	pub(super) fn FromStream(
		Stream: WebSocketStream<MaybeTlsStream<TcpStream>>,

		Address: String,

		Secret: Option<String>,
	) -> Arc<Self> {
		let (Sink, Source) = Stream.split();

		let Sink = Arc::new(Mutex::new(Sink));

		let Pending: Pending::WebSocketPending =
			Arc::new(bbtree::BBTreeMap::new());

		let SelfReference = Arc::new(Self {
			Address,
			Closed: AtomicBool::new(false),
			NextIdentifier: AtomicU64::new(1),
			Pending: Pending.clone(),
			Secret,
			Sink,
		});

		SelfReference.SpawnReader(Source);

		SelfReference
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU64},
};

use futures_util::StreamExt;
use tokio::{net::TcpStream, sync::Mutex};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use super::{super::Pending, WebSocketClient};
