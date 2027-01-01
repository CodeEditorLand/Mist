//! # Client::ConnectWithSecret: dial with the shared secret header
//!
//! ## Contract
//!
//! - `ConnectWithSecret(<Address>, <Secret>) -> Result<Arc<Struct>>`: dials
//!   with `X-Land-Secret` on the upgrade and spawns the reader task.
//!
//! ## Limits
//!
//! - Native clients only; browsers use the query-parameter/subprotocol forms.

impl WebSocketClient {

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

		Secret:&Secret::WebSocketSecret,
	) -> Result<Arc<Self>> {
		let mut RequestValue = Address.into_client_request()?;

		RequestValue
			.headers_mut()
			.insert("X-Land-Secret", HeaderValue::from_str(&Secret.AsHex())?);

		let (Stream, _Response) = connect_async(RequestValue).await?;

		Ok(Self::FromStream(Stream, Address.to_string(), Some(Secret.AsHex())))
	}
}

use std::sync::Arc;

use anyhow::Result;

use tokio_tungstenite::{
	connect_async,
	tungstenite::{client::IntoClientRequest, http::HeaderValue},
};

use super::{super::Secret, WebSocketClient};
