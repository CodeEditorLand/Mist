//! # WebSocket::Client: the client side of the bridge
//!
//! ## Contract
//!
//! - `Struct`: the write half of an established WebSocket, the pending-request
//!   map, the identifier counter and the closed flag.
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
//! - Refuses a call after close with `Error::Enum::ConnectionClosed`, a send
//!   failure with `Error::Enum::SendFailed`, a dropped response channel with
//!   `Error::Enum::Cancelled`, and a deadline with `Error::Enum::Timeout`
//!   naming the method, identifier and millis (mechanism: `Result<Value,
//!   String>`).
//! - `MUST NOT` outlive its request: the deadline is local to `invoke`'s
//!   future, so no timer survives a settled request (mechanism:
//!   `tokio::time::timeout` dropped with the future).
//!
//! ## Limits
//!
//! - A timed-out request may still run on the peer: a late reply is warned
//!   about and dropped.
//! - Reconnect is explicit (`Reconnect`), not automatic: a closed client stays
//!   closed until the caller reconnects or creates a new `Struct`.
//! - The reader task ignores malformed frames and frames whose `id` is not a
//!   number.

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU64, Ordering},
};

use anyhow::Result;
use futures_util::{
	SinkExt, StreamExt,
	stream::{SplitSink, SplitStream},
};
use serde_json::Value;
use tokio::{
	net::TcpStream,
	sync::{Mutex, oneshot},
};
use tokio_tungstenite::{
	MaybeTlsStream,
	WebSocketStream,
	connect_async,
	tungstenite::{
		Message,
		Utf8Bytes,
		client::IntoClientRequest,
		http::HeaderValue,
	},
};

use super::{Error, Pending, Secret, Timeout};

/// Client-side WebSocket connection.
///
/// Holds the write half of the WebSocket and a map of pending
/// requests keyed by identifier.
pub struct Struct {
	/// Write half of the WebSocket stream.
	///
	/// `connect_async` returns `WebSocketStream<MaybeTlsStream<TcpStream>>`
	/// (the TLS wrapper is a no-op when the URL is `ws://` rather than
	/// `wss://`, but the type still has to thread through).
	Sink: Arc<
		Mutex<SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, Message>>,
	>,

	/// In-flight requests keyed by request identifier.
	Pending:Pending::Type,

	/// Counter for the next request identifier.
	NextIdentifier:AtomicU64,

	/// Set once the reader task ends.
	Closed:AtomicBool,

	/// Address this client dialled, kept for `Reconnect`.
	Address:String,

	/// Secret hex used on the upgrade (if any), kept for `Reconnect`.
	Secret:Option<String>,
}

impl Struct {
	/// Connects to a Mist WebSocket server at `Address`
	/// (e.g. `ws://127.0.0.1:5051`). Spawns a background reader
	/// task that drains incoming frames and resolves pending
	/// requests.
	///
	/// # Parameters
	///
	/// * `Address` - The WebSocket server URL (ws:// or wss:// scheme).
	///
	/// # Returns
	///
	/// A new `Struct` wrapped in `Arc`.
	pub async fn Connect(Address:&str) -> Result<Arc<Self>> {
		let (Stream, _Response) = connect_async(Address).await?;

		Ok(Self::FromStream(Stream, Address.to_string(), None))
	}

	/// Connects with the per-spawn shared secret attached as the
	/// `X-Land-Secret` upgrade header. Native clients (Grove, Cocoon)
	/// use this against a secret-enforcing `Serve::Fn` server;
	/// browser clients use the query-parameter/subprotocol forms
	/// instead since they cannot set upgrade headers.
	///
	/// # Parameters
	///
	/// * `Address` - The WebSocket server URL (ws:// or wss:// scheme).
	/// * `Secret` - The shared secret for upgrade-time authentication.
	///
	/// # Returns
	///
	/// A new `Struct` wrapped in `Arc`.
	pub async fn ConnectWithSecret(
		Address:&str,

		Secret:&Secret::Struct,
	) -> Result<Arc<Self>> {
		let mut RequestValue = Address.into_client_request()?;

		RequestValue
			.headers_mut()
			.insert("X-Land-Secret", HeaderValue::from_str(&Secret.AsHex())?);

		let (Stream, _Response) = connect_async(RequestValue).await?;

		Ok(Self::FromStream(
			Stream,
			Address.to_string(),
			Some(Secret.AsHex()),
		))
	}

	/// Re-dials the address this client was created with (and re-sends the
	/// same `X-Land-Secret` when one was used), swaps the write half and
	/// spawns a new reader task.
	///
	/// Refuses while the connection is still open.
	pub async fn Reconnect(self:&Arc<Self>) -> Result<()> {
		if !self.Closed.load(Ordering::Relaxed) {
			return Err(anyhow::anyhow!("connection is still open"));
		}

		let (Stream, _Response) = match &self.Secret {
			Some(Hex) => {
				let mut RequestValue =
					self.Address.as_str().into_client_request()?;

				RequestValue
					.headers_mut()
					.insert("X-Land-Secret", HeaderValue::from_str(Hex)?);

				connect_async(RequestValue).await?
			},

			None => connect_async(self.Address.as_str()).await?,
		};

		let (Sink, Source) = Stream.split();

		*self.Sink.lock().await = Sink;

		self.Closed.store(false, Ordering::Relaxed);

		self.SpawnReader(Source);

		Ok(())
	}

	/// Wraps an established WebSocket stream in a `Struct`: splits the
	/// stream, spawns the reader task, and wires the pending-request
	/// map.
	fn FromStream(
		Stream:WebSocketStream<MaybeTlsStream<TcpStream>>,

		Address:String,

		Secret:Option<String>,
	) -> Arc<Self> {
		let (Sink, Source) = Stream.split();

		let Sink = Arc::new(Mutex::new(Sink));

		let Pending:Pending::Type = Arc::new(bbtree::BBTreeMap::new());

		let SelfReference = Arc::new(Self {
			Address,
			Closed:AtomicBool::new(false),
			NextIdentifier:AtomicU64::new(1),
			Pending:Pending.clone(),
			Secret,
			Sink,
		});

		SelfReference.SpawnReader(Source);

		SelfReference
	}

	/// Spawns the reader task: drains incoming frames and resolves pending
	/// request senders by id; marks the client closed and drains pending
	/// requests when the stream ends.
	fn SpawnReader(
		self:&Arc<Self>,

		mut Source:SplitStream<WebSocketStream<MaybeTlsStream<TcpStream>>>,
	) {
		let SelfForReader = Arc::clone(self);

		tokio::spawn(async move {
			while let Some(MessageResult) = Source.next().await {
				match M!(Take_Ok_Or(MessageResult, M, _, break)) {
					Message::Text(Text) => {
						match serde_json::from_str::<Value>(&Text) {
							Ok(Envelope) => {
								let Identifier =
									M!(Envelope |> Key("id") |> Numbered);

								match Identifier {
									Some(Identifier) => {
										let Sender = SelfForReader
											.Pending
											.remove(&Identifier);

										match Sender {
											Some(Sender) => {
												if Sender
													.send(
														match M!(
															Envelope
																|> Key("error")
																|> Clone
														) {
															Some(
																ErrorValue,
															) => {
																Err(ErrorValue
																	.to_string(
																	))
															},

															None => {
																Ok(M!(Envelope
																	|> Key("result")
																	|> Clone
																	|> Null))
															},
														},
													)
													.is_err()
												{
													tracing::warn!(target:"Mist::WebSocket", "reader: reply channel closed for request {} (late reply after timeout/cancel)", Identifier);
												}
											},

											None => {},
										}
									},

									None => {},
								}
							},

							Err(_) => {},
						}
					},
					Message::Close(_) => break,
					_ => {},
				}
			}

			SelfForReader.Closed.store(true, Ordering::Relaxed);

			// Drain any remaining pending senders with disconnect errors.
			let mut Keys:Vec<u64> = Vec::new();

			let _ =
				SelfForReader.Pending.scan::<u64, ()>(.., |Identifier, _| {
					Keys.push(*Identifier);

					std::ops::ControlFlow::Continue(())
				});

			for Identifier in Keys {
				let Sender = M!(Let_Some(
					SelfForReader.Pending.remove(&Identifier),
					Sender,
					{
						continue;
					}
				));

				if Sender.send(Err("connection closed".into())).is_err() {
					tracing::warn!(target:"Mist::WebSocket", "drain: reply channel closed for pending request {}", Identifier);
				}
			}
		});
	}

	/// Invokes a remote method.
	///
	/// Returns the result Value or an error string. Pending requests
	/// are tracked by identifier. A reply resolves the request; a
	/// disconnect drain yields `Err("connection closed")`. If the peer
	/// stays connected but silent, the request times out after
	/// `Timeout::Const` with a typed [`Error::Enum::Timeout`] message
	/// instead of remaining pending forever.
	///
	/// # Parameters
	///
	/// * `Method` - The JSON-RPC method name.
	/// * `Params` - The JSON parameter value.
	///
	/// # Returns
	///
	/// The result `Value` on success, or an error `String`.
	pub async fn invoke(
		&self,

		Method:&str,

		Params:Value,
	) -> Result<Value, String> {
		if self.Closed.load(Ordering::Relaxed) {
			tracing::warn!(target:"Mist::WebSocket", "invoke({}) rejected: connection already closed", Method);

			return Err(Error::Enum::ConnectionClosed.to_string());
		}

		let Identifier = self.NextIdentifier.fetch_add(1, Ordering::Relaxed);

		let (Tx, Rx) = oneshot::channel();

		let _ = self.Pending.insert(Identifier, Tx);

		match self
			.Sink
			.lock()
			.await
			.send(Message::Text(Utf8Bytes::from(serde_json::json!({ "id": Identifier, "method": Method, "params": Params }).to_string())))
			.await {
			Err(Error) => {
				// Defensive: drop the sender inserted above so the reader's
				// reply path or the disconnect drain cannot settle this request
				// a second time after the send failure.

				if self.Pending.remove(&Identifier).is_none() {
					tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) send failed but pending entry was already removed", Method, Identifier);
				}

				tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) send failed: {}", Method, Identifier, Error);

				return Err(Error::Enum::SendFailed.to_string());
			},

			Ok(_) => {},
		}

		// Per-request deadline. `tokio::time::timeout` owns `Rx`; its future
		// is dropped on every exit below, which cancels the timer:
		//   - reply                 -> Rx ready, timeout returns, timer
		//     dropped;
		//   - disconnect drain/close -> reader sends `Err("connection closed")`
		//     into Rx, same drop path;
		//   - send failure          -> returned above, before a timer exists;
		//   - cancellation          -> Rx resolves Err, timer dropped;
		//   - deadline              -> elapsed, pending removed, timer dropped.
		// No timer outlives a settled request; the wire format is unchanged
		// because the deadline is local to this future.
		let Deadline = Timeout::Fn();

		match tokio::time::timeout(Deadline, Rx).await {
			Ok(Ok(Result)) => Result,

			Ok(Err(_)) => {
				// The response sender was dropped without a value. Remove any
				// lingering entry under the reader's lock and warn; never
				// report a cancelled channel as a successful reply.

				if self.Pending.remove(&Identifier).is_none() {
					tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) cancelled but pending entry was already removed", Method, Identifier);
				}

				tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) request cancelled: response channel closed", Method, Identifier);

				Err(Error::Enum::Cancelled.to_string())
			},

			Err(_) => {
				// The peer stayed connected and produced no reply. Remove the
				// pending sender under the same lock the reader uses so a late
				// reply or the drain cannot double-settle; dropping the sender
				// closes the channel, so a late send fails and is warned about
				// by the reader instead of yielding a false success.

				if self.Pending.remove(&Identifier).is_none() {
					tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) timed out but pending entry was already removed (settled concurrently)", Method, Identifier);
				}

				let Error = Error::Enum::Timeout {
					Identifier,

					Method:Method.to_string(),

					Millis:Deadline.as_millis() as u64,
				};

				tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) {}", Method, Identifier, Error);

				Err(Error.to_string())
			},
		}
	}

	/// Sends a one-way notification (no response expected).
	///
	/// # Parameters
	///
	/// * `Method` - The JSON-RPC method name.
	/// * `Params` - The JSON parameter value.
	///
	/// # Returns
	///
	/// `Ok(())` on success, or an error `String`.
	pub async fn notify(
		&self,

		Method:&str,

		Params:Value,
	) -> Result<(), String> {
		if self.Closed.load(Ordering::Relaxed) {
			return Err("connection closed".into());
		}

		let Text = serde_json::json!({ "id": Value::Null, "method": Method, "params": Params }).to_string();

		M!(self.Sink
			.lock()
			.await
			.send(Message::Text(Utf8Bytes::from(Text)))
			.await
			|> Text)
	}

	/// Returns `true` if the WebSocket connection has been closed.
	///
	/// Once closed, further [`invoke`](Self::invoke) and
	/// [`notify`](Self::notify) calls return
	/// `Err("connection closed")` immediately. A new `Struct` must be
	/// created via [`Connect`](Self::Connect) to re-establish the
	/// channel.
	pub fn IsClosed(&self) -> bool { self.Closed.load(Ordering::Relaxed) }
}
