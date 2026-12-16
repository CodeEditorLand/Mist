//! # WebSocket::Client: the client side of the bridge
//!
//! ## What this is
//!
//! Holds the write half of an established WebSocket and the map of pending
//! requests keyed by identifier. `Connect` dials plain, `ConnectWithSecret`
//! dials with the per-spawn secret on the upgrade, and `FromStream` wraps a
//! stream that is already open.
//!
//! ## What it refuses
//!
//! - A pending request that never settles: a reply, a disconnect drain, a send
//!   failure, a cancellation and a deadline each remove the entry, and the
//!   deadline reports `Error::Enum::Timeout` rather than leaving it pending.
//! - A timer that outlives its request: the deadline is local to `invoke`'s
//!   future, so the wire format is unchanged.

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
};

use anyhow::Result;
use futures_util::{SinkExt, StreamExt, stream::SplitSink};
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
	// `connect_async` returns `WebSocketStream<MaybeTlsStream<TcpStream>>`
	// (the TLS wrapper is a no-op when the URL is `ws://` rather than
	// `wss://`, but the type still has to thread through).
	Sink: Arc<
		Mutex<SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, Message>>,
	>,

	Pending:Pending::Type,

	NextIdentifier:AtomicU64,

	Closed:AtomicBool,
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
	/// A new `Client` instance wrapped in `Arc`.
	pub async fn Connect(Address:&str) -> Result<Arc<Self>> {
		let (Stream, _Response) = connect_async(Address).await?;

		Ok(Self::FromStream(Stream))
	}

	/// Connects with the per-spawn shared secret attached as the
	/// `X-Land-Secret` upgrade header. Native clients (Grove, Cocoon)
	/// use this against a secret-enforcing [`ServeLocal`] server;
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
	/// A new `Client` instance wrapped in `Arc`.
	pub async fn ConnectWithSecret(
		Address:&str,

		Secret:&Secret::Struct,
	) -> Result<Arc<Self>> {
		let mut RequestValue = Address.into_client_request()?;

		RequestValue
			.headers_mut()
			.insert("X-Land-Secret", HeaderValue::from_str(&Secret.as_hex())?);

		let (Stream, _Response) = connect_async(RequestValue).await?;

		Ok(Self::FromStream(Stream))
	}

	/// Wraps an established WebSocket stream in a `Client`: splits the
	/// stream, spawns the reader task, and wires the pending-request
	/// map.
	fn FromStream(
		Stream:WebSocketStream<MaybeTlsStream<TcpStream>>,
	) -> Arc<Self> {
		let (Sink, mut Source) = Stream.split();

		let Sink = Arc::new(Mutex::new(Sink));

		let Pending:Pending::Type = Arc::new(bbtree::BBTreeMap::new());

		let SelfReference = Arc::new(Self {
			Sink,
			Pending:Pending.clone(),
			NextIdentifier:AtomicU64::new(1),
			Closed:AtomicBool::new(false),
		});

		// Reader task: drains incoming frames and resolves pending
		// request senders by id.
		let SelfForReader = SelfReference.clone();

		tokio::spawn(async move {
			while let Some(MessageResult) = Source.next().await {
				let Frame = match MessageResult {
					Ok(M) => M,
					Err(_) => break,
				};

				match Frame {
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
												let Result = match Envelope
													.get("error")
												{
													Some(ErrorValue) => {
														Err(ErrorValue
															.to_string())
													},

													None => {
														Ok(M!(Valued(
															Envelope, "result"
														)))
													},
												};

												if Sender.send(Result).is_err()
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

			let _ = SelfForReader.Pending.scan::<u64, ()>(
				..,
				|Identifier, _| {
					Keys.push(*Identifier);

					std::ops::ControlFlow::Continue(())
				},
			);

			for Identifier in Keys {
				let Some(Sender) = SelfForReader.Pending.remove(&Identifier) else {
					continue;
				};

				if Sender.send(Err("connection closed".into())).is_err() {
					tracing::warn!(target:"Mist::WebSocket", "drain: reply channel closed for pending request {}", Identifier);
				}
			}
		});

		SelfReference
	}

	/// Invokes a remote method.
	///
	/// Returns the result Value or an error string. Pending requests
	/// are tracked by identifier. A reply resolves the request; a
	/// disconnect drain yields `Err("connection closed")`. If the peer
	/// stays connected but silent, the request times out after
	/// [`Timeout::Const`] with a typed [`Error::Enum::Timeout`] message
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

		let Envelope = serde_json::json!({ "id": Identifier, "method": Method, "params": Params });

		let Text = Envelope.to_string();

		let SendResult = self
			.Sink
			.lock()
			.await
			.send(Message::Text(Utf8Bytes::from(Text)))
			.await;

		match SendResult {
			Err(Error) => {
				// Defensive: drop the sender inserted above so the reader's
				// reply path or the disconnect drain cannot settle this request
				// a second time after the send failure.
				let Removed = self.Pending.remove(&Identifier);

				if Removed.is_none() {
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
				let Removed = self.Pending.remove(&Identifier);

				if Removed.is_none() {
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
				let Removed = self.Pending.remove(&Identifier);

				if Removed.is_none() {
					tracing::warn!(target:"Mist::WebSocket", "invoke({}/{}) timed out but pending entry was already removed (settled concurrently)", Method, Identifier);
				}

				let Error = Error::Enum::Timeout {
					Method:Method.to_string(),

					Identifier,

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

		let Envelope = serde_json::json!({ "id": Value::Null, "method": Method, "params": Params });

		let Text = Envelope.to_string();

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
	/// `Err("connection closed")` immediately. A new `Client` must be
	/// created via [`connect`](Self::connect) to re-establish the
	/// channel.
	pub fn is_closed(&self) -> bool { self.Closed.load(Ordering::Relaxed) }
}
