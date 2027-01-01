//! # Client::SpawnReader: drain incoming frames and settle pending requests
//!
//! ## Contract
//!
//! - `SpawnReader(self: &Arc<Self>, <Source>)`: spawns the reader task through
//!   `Hosted::Execution::Spawn::Owned` on the current Tokio runtime; it resolves
//!   pending request senders by id, marks the client closed and drains pending
//!   requests when the stream ends.
//!
//! ## Limits
//!
//! - Malformed frames and frames whose `id` is not a number are ignored.

impl WebSocketClient {

	/// Spawns the reader task: drains incoming frames and resolves pending
	/// request senders by id; marks the client closed and drains pending
	/// requests when the stream ends.
	pub(super) fn SpawnReader(
		self: &Arc<Self>,

		mut Source:SplitStream<WebSocketStream<MaybeTlsStream<TcpStream>>>,
	) {
		let SelfForReader = Arc::clone(self);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,

			async move {
			while let Some(MessageResult) = Source.next().await {
				match M!(Take_Ok_Or(MessageResult, M, _, break)) {
					Message::Text(Text) => {
						match serde_json::from_str::<Value>(&Text) {
							Ok(Envelope) => {
								match M!(Envelope |> Key("id") |> Numbered) {
									Some(Identifier) => {
										match SelfForReader
											.Pending
											.remove(&Identifier)

										{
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
				if M!(Let_Some(
					SelfForReader.Pending.remove(&Identifier),

					Sender,

					{
						continue;
					}
				))
				.send(Err("connection closed".into()))
				.is_err()

				{
					tracing::warn!(target:"Mist::WebSocket", "drain: reply channel closed for pending request {}", Identifier);
				}
			}
			},
		)
		.expect("Mist websocket reader requires a Tokio runtime");
	}
}

use std::sync::{Arc, atomic::Ordering};

use futures_util::{StreamExt, stream::SplitStream};

use serde_json::Value;

use tokio::net::TcpStream;

use tokio_tungstenite::{
	MaybeTlsStream,
	WebSocketStream,
	tungstenite::Message,
};

use super::WebSocketClient;
