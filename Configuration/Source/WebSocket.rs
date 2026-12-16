//! # Mist::WebSocket: JSON-RPC over WebSocket
//!
//! ## What this is
//!
//! Local-first JSON-RPC for the Sky <-> Cocoon direct path (B7-S6), removing
//! the Tauri-invoke plus Mountain-gRPC double hop on extension-API traffic.
//! Every text frame is a JSON envelope - `{id, method, params}` for a request,
//! `{id, result}` or `{id, error}` for a reply - and a null id is a
//! notification the peer must not answer.
//!
//! ## What it refuses
//!
//! - An unauthenticated upgrade, when a secret is configured: the header, the
//!   query parameter and the subprotocol are the only three forms accepted.
//! - A forwarded frame: binary frames are logged and ignored until phase 2.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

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
