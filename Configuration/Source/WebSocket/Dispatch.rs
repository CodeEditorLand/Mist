//! # Mist::WebSocket::Dispatch: authorization, credentials and method dispatch
//!
//! Router for the dispatch children; each child owns its contract.

#[path = "Authorize.rs"]
pub mod Authorize;

#[path = "Credential.rs"]
pub mod Credential;

#[path = "Fallback.rs"]
pub mod Fallback;

#[path = "Handler.rs"]
pub mod Handler;

#[path = "Registry.rs"]
pub mod Registry;
