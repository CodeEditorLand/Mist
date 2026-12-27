//! # Template: Mist's local lexemes
//!
//! ## Contract
//!
//! - `L!` local `M!` lexicon inherits the shared Factory shapes and adds two
//!   crate-specific shapes: `Header_Text(<Value>, <Key>)` yielding
//!   `HeaderMap::get(<Key>).and_then(HeaderValue::to_str)` and
//!   `Query_Option(<Value>)` yielding `uri().query()`.
//! - `MUST` be declared before its consumers: `Library.rs` mounts it with
//!   `#[macro_use] pub mod Template`.
//! - Refuses anything outside the shared Factory lexicon and these two shapes
//!   (mechanism: `L!` shape table).
//!
//! ## Limits
//!
//! - No JSON accessor: the shared `Texted` atom reads `serde_json::Value`,
//!   while these shapes read `http::HeaderMap` values, so the two cannot
//!   substitute for each other.
//!
//! Because: both the `X-Land-Secret` and `Sec-WebSocket-Protocol` gates apply
//! the same header-to-string step, and one shape keeps that rule in one place.

L! {
	local M

	shape Header_Text(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.to_str().ok())
	};

	shape Query_Option(Value) = quote {
		(#Value).uri().query()
	};
}

use Lexeme::L;
