//! # WebSocket::Registry: the method dispatch table
//!
//! ## Contract
//!
//! - `Struct`: a `BBTreeMap<String, Handler::Type>` of handlers plus an
//!   `RwLock<Option<Fallback::Type>>` fallback.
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

use std::sync::Arc;

use bbtree::BBTreeMap;

use tokio::sync::RwLock;

use super::{Fallback, Handler};

/// Method dispatch table mapping JSON-RPC method names to handlers.
#[derive(Default)]
pub struct Struct {

	/// Registered handlers keyed by method name.
	Handlers:BBTreeMap<String, Handler::Type>,

	/// Optional fallback for methods with no registration.
	DefaultHandler:RwLock<Option<Fallback::Type>>,
}

impl Struct {

	/// An empty registry: no methods, no fallback.
	pub fn New() -> Arc<Self> { Arc::new(Self::default()) }

	/// Registers a handler for one method name, replacing any earlier one.
	pub async fn Register(&self, Method:String, Handler:Handler::Type) {
		let _ = self.Handlers.insert(Method, Handler);
	}

	/// Registers the fallback invoked for a method with no registration.
	pub async fn RegisterDefault(&self, Handler:Fallback::Type) {
		*self.DefaultHandler.write().await = Some(Handler);
	}

	/// The handler for `Method`, if one is registered.
	pub async fn Lookup(&self, Method:&str) -> Option<Handler::Type> {
		self.Handlers.get_cloned(Method)
	}

	/// The fallback, if one is registered.
	pub async fn LookupDefault(&self) -> Option<Fallback::Type> {
		self.DefaultHandler.read().await.clone()
	}
}
