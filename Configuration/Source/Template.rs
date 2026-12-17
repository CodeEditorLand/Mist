//! # Template: Mist's local lexemes
//!
//! ## What this is
//!
//! The local `M!` lexicon for Mist's HTTP header reads. The WebSocket upgrade
//! gate reads `http::HeaderMap` values (`HeaderValue::to_str`), not
//! `serde_json::Value`, so the shared `Texted` atom cannot name them.
//!
//! ## Why it exists
//!
//! Both the `X-Land-Secret` and `Sec-WebSocket-Protocol` gates apply the same
//! header-to-string step; one shape keeps that rule in one place.
//!
//! ## What it refuses
//!
//! - A shape whose fold fails: refused at the shape's name span.
//! - Anything outside the declared shapes: `M!` has only these arms.

use FactoryMacro::L;

L! {
	local M

	shape Header_Text(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.to_str().ok())
	};

	shape Query_Option(Value) = quote {
		(#Value).uri().query()
	};
}
