//! # WebSocket::Registry: the method dispatch table
//!
//! ## What this is
//!
//! Maps a method name to its handler, plus the optional fallback. Lookups are
//! read-dominated - one per inbound frame - so the handler table is a
//! concurrent `BBTreeMap`: concurrent connections never serialise on dispatch.
//!
//! ## What it refuses
//!
//! - A duplicate method: registering a name twice replaces the earlier handler,
//!   so the table holds one handler per name by construction.

use std::sync::Arc;

use bbtree::BBTreeMap;
use tokio::sync::RwLock;

use super::{Fallback, Handler};

#[derive(Default)]
pub struct Struct {
	Handlers:BBTreeMap<String, Handler::Type>,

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
