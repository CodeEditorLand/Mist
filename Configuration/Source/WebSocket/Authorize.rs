//! # WebSocket::Authorize: the upgrade gate
//!
//! ## What this is
//!
//! Accepts an upgrade when the hex secret arrives as an `X-Land-Secret` header,
//! a `?secret=<hex>` query parameter, or a `Sec-WebSocket-Protocol` entry - the
//! three forms native and browser clients can each produce. A matched
//! subprotocol is echoed back, as RFC 6455 requires for the browser to keep the
//! connection.
//!
//! ## What it refuses
//!
//! - An unauthenticated upgrade: none of the three forms is `403 Forbidden`.

use tokio_tungstenite::tungstenite::{
	handshake::server::{ErrorResponse, Request, Response},
	http::{HeaderValue, StatusCode},
};

use super::Credential;

/// Authorizes a WebSocket upgrade request by checking the shared
/// secret.
///
/// Accepts the request when the hex secret is presented via the
/// `X-Land-Secret` header, a `?secret=<hex>` query parameter, or a
/// `Sec-WebSocket-Protocol` subprotocol entry (browser clients).
/// Matched subprotocols are echoed back, as RFC 6455 requires for
/// the browser to keep the connection open.
pub(crate) fn Fn(
	RequestValue:&Request,

	mut ResponseValue:Response,

	ExpectedHex:&str,
) -> Result<Response, ErrorResponse> {
	let HeaderMatch = RequestValue
		.headers()
		.get("X-Land-Secret")
		.and_then(|V| V.to_str().ok())
		.map(|V| Credential::Fn(V, ExpectedHex))
		.unwrap_or(false);

	let QueryMatch = RequestValue
		.uri()
		.query()
		.map(|Query| {
			Query.split('&').any(|Pair| {
				Pair.strip_prefix("secret=")
					.map(|V| Credential::Fn(V, ExpectedHex))
					.unwrap_or(false)
			})
		})
		.unwrap_or(false);

	let ProtocolMatch = RequestValue
		.headers()
		.get("Sec-WebSocket-Protocol")
		.and_then(|V| V.to_str().ok())
		.map(|List| {
			List.split(',')
				.any(|Entry| Credential::Fn(Entry.trim(), ExpectedHex))
		})
		.unwrap_or(false);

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
