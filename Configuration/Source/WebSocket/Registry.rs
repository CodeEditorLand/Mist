//! # WebSocket::Registry: the method dispatch table
//!
//! ## Contract
//!
//! - `Struct`: a `BBTreeMap<String, Handler::Type>` of handlers plus an
//!   `RwLock<Option<Fallback::Type>>` fallback; its methods live in child
//!   leaves (`New`, `Register`, `RegisterDefault`, `Lookup`, `LookupDefault`).
//! - `New() -> Arc<Struct>`: an empty registry with no methods and no fallback;
//!   `Register(<Method>, <Handler>)` inserts a handler;
//!   `RegisterDefault(<Handler>)` sets the fallback; `Lookup(<Method>) ->
//!   Option<Handler::Type>` and `LookupDefault() -> Option<Fallback::Type>`
//!   read them.
//! - `MUST` hold one handler per method name: registering a name twice replaces
//!   the earlier handler (mechanism: `BBTreeMap::insert`).
//!
//! ## Limits
//!
//! - No fallback is installed by `New`: with none registered, `Connection::Fn`
//!   answers `Unknown method`.
//!
//! Because: lookups are read-dominated, one per inbound frame, so the handler
//! table is a concurrent `BBTreeMap` and concurrent connections never serialise
//! on dispatch.

#[path = "Registry/Lookup.rs"]
mod Lookup;

#[path = "Registry/LookupDefault.rs"]
mod LookupDefault;

#[path = "Registry/New.rs"]
mod New;

#[path = "Registry/Register.rs"]
mod Register;

#[path = "Registry/RegisterDefault.rs"]
mod RegisterDefault;

/// Method dispatch table mapping JSON-RPC method names to handlers.
#[derive(Default)]
pub struct WebSocketRegistry {
	/// Registered handlers keyed by method name.
	Handlers:BBTreeMap<String, Handler::WebSocketHandlerType>,

	/// Optional fallback for methods with no registration.
	DefaultHandler:RwLock<Option<Fallback::WebSocketFallback>>,
}

use bbtree::BBTreeMap;
use tokio::sync::RwLock;

use super::{Fallback, Handler};
