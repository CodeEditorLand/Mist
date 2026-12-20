//! # Mist::WebSocket: JSON-RPC over WebSocket
//!
//! ## Contract
//!
//! - Declares `Authorize`, `Client`, `Connection`, `Credential`, `Error`,
//!   `Fallback`, `Handler`, `Pending`, `Registry`, `Secret`, `Serve` and
//!   `Timeout`.
//! - Wire format: every text frame is a JSON envelope, `{id, method, params}`
//!   for a request and `{id, result}` or `{id, error}` for a reply; a null id
//!   is a notification the peer must not answer. A text frame that is a JSON
//!   array is a JSON-RPC 2.0 batch: its non-notification replies are sent back
//!   as one JSON array, an all-notification batch sends nothing, and an empty
//!   array answers a single `Invalid Request` (`-32600`).
//! - `MUST` refuse an unauthenticated upgrade when a secret is configured: the
//!   header, the query parameter and the subprotocol are the only three forms
//!   accepted (mechanism: `Authorize::Fn` returns `Err(ErrorResponse)` with
//!   `403`).
//! - `MUST NOT` dispatch a binary frame: binary frames are logged and ignored
//!   until phase 2 (mechanism: `match` arm in `Connection::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: schema index; this file declares its children and
//!   holds no definition of its own.
//! - Reconnect is explicit on the client (`Client::Struct::Reconnect`); no
//!   automatic retry/backoff or binary payload path exists in this module
//!   tree.
//!
//! Because: it removes the Tauri-invoke plus Mountain-gRPC double hop on
//! extension-API traffic for the Sky <-> Cocoon direct path.

pub mod Authorize;

pub mod Client;

pub mod Connection;

pub mod Credential;

pub mod Error;

pub mod Fallback;

pub mod Handler;

pub mod Pending;

pub mod Registry;

pub mod Secret;

pub mod Serve;

pub mod Timeout;
