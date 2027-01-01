//! # Client::Reconnect: re-dial the stored address
//!
//! ## Contract
//!
//! - `Reconnect(self: &Arc<Self>) -> Result<()>`: re-dials the stored address
//!   (re-sending `X-Land-Secret` when one was used), swaps the write half,
//!   clears the closed flag and spawns a fresh reader task; refuses while the
//!   connection is still open.
//!
//! ## Limits
//!
//! - Explicit only; a closed client stays closed until the caller reconnects or
//!   creates a new `Struct`.

impl WebSocketClient {

	/// Re-dials the address this client was created with (and re-sends the
	/// same `X-Land-Secret` when one was used), swaps the write half and
	/// spawns a new reader task.
	///
	/// Refuses while the connection is still open.
	pub async fn Reconnect(self: &Arc<Self>) -> Result<()> {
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
}

use std::sync::{Arc, atomic::Ordering};

use anyhow::Result;

use futures_util::StreamExt;

use tokio_tungstenite::{
	connect_async,
	tungstenite::{client::IntoClientRequest, http::HeaderValue},
};

use super::WebSocketClient;
