//! # WebSocket::Authorize: the upgrade gate
//!
//! ## Contract
//!
//! - `Fn(<Request>, <Response>, <ExpectedHex>) -> Result<Response,
//!   ErrorResponse>`: accepts the upgrade when the hex secret matches through
//!   `X-Land-Secret`, `?secret=<hex>`, or a `Sec-WebSocket-Protocol` entry
//!   (mechanism: `Credential::Fn`).
//! - `MUST` refuse an unauthenticated upgrade: none of the three forms matching
//!   returns `403 Forbidden` (mechanism: `Result` `Err(ErrorResponse)`).
//! - `MUST` echo `Sec-WebSocket-Protocol: <ExpectedHex>` when the subprotocol
//!   matched and the value is a valid header; an invalid header value is
//!   skipped (mechanism: `HeaderValue::from_str` `match`).
//!
//! ## Limits
//!
//! - Records a rejection only as a `tracing::warn!`; no rate limit or lockout.
//! - The comparison is `Credential::Fn`'s; the gate adds no nonce, timestamp or
//!   replay window.

/// Authorizes a WebSocket upgrade request by checking the shared
/// secret.
///
/// Accepts the request when the hex secret is presented via the
/// `X-Land-Secret` header, a `?secret=<hex>` query parameter, or a
/// `Sec-WebSocket-Protocol` subprotocol entry (browser clients).
/// Matched subprotocols are echoed back, as RFC 6455 requires for
/// the browser to keep the connection open.
pub(crate) fn Fn(
	RequestValue: &Request,

	mut ResponseValue: Response,

	ExpectedHex: &str,
) -> Result<Response, ErrorResponse> {
	let HeaderMatch = M!(
		RequestValue.headers()
			|> Header_Text("X-Land-Secret")
			|> Map(|V| Credential::Fn(V, ExpectedHex))
			|> Or(false)
	);

	let QueryMatch = M!(
		RequestValue
			|> Query_Option
			|> Map(|Query| {
				Query.split('&').any(|Pair| {
					Pair.strip_prefix("secret=")
						.map(|V| Credential::Fn(V, ExpectedHex))
						.unwrap_or(false)
				})
			})
			|> Or(false)
	);

	let ProtocolMatch = M!(
		RequestValue.headers()
			|> Header_Text("Sec-WebSocket-Protocol")
			|> Map(|List| {
				List.split(',')
					.any(|Entry| Credential::Fn(Entry.trim(), ExpectedHex))
			})
			|> Or(false)
	);

	if !(HeaderMatch || QueryMatch || ProtocolMatch) {
		tracing::warn!(target: "Mist::WebSocket", "upgrade rejected: missing or invalid shared secret");

		let mut Rejection = ErrorResponse::new(Some(
			"Forbidden: invalid or missing X-Land-Secret".to_string(),
		));

		*Rejection.status_mut() = StatusCode::FORBIDDEN;

		return Err(Rejection);
	}

	if ProtocolMatch {
		match HeaderValue::from_str(ExpectedHex) {
			Ok(Echo) => {
				ResponseValue
					.headers_mut()
					.insert("Sec-WebSocket-Protocol", Echo);
			},

			Err(_) => {},
		}
	}

	Ok(ResponseValue)
}

use tokio_tungstenite::tungstenite::{
	handshake::server::{ErrorResponse, Request, Response},
	http::{HeaderValue, StatusCode},
};

use super::Credential;
