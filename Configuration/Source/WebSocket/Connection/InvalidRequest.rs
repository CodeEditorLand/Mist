//! # Connection::InvalidRequest: the JSON-RPC 2.0 Invalid Request reply
//!
//! ## Contract
//!
//! - `Fn() -> Value`: the `-32600` `Invalid Request` error response with a null
//!   `id`.
//!
//! ## Limits
//!
//! - Fixed payload; carries no request details.

/// The JSON-RPC 2.0 `Invalid Request` error response (`-32600`, null id).
pub(super) fn Fn() -> Value {

	serde_json::json!({
		"error": { "code": -32600, "message": "Invalid Request" },
		"id": null,
	})
}

use serde_json::Value;
