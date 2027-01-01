//! # Tokio::New: build the loopback DNS client resolver
//!
//! ## Contract
//!
//! - `New(<Port>) -> Struct`: stores the port of Mist's own DNS server on
//!   `127.0.0.1` and starts with an empty cache, no search domains and no hosts
//!   entries.
//!
//! ## Limits
//!
//! - Construction only stores configuration; no query is sent and no system
//!   hosts file or resolver configuration is read.

impl ResolverTokio {
	/// Builds a resolver for the loopback DNS server on `Port`.
	pub fn New(Port: u16) -> Self {
		Self {
			Port,

			Cache: Arc::new(Mutex::new(Cache::Table::new())),

			Search: Vec::new(),

			Hosts: Arc::new(Hosts::Table::new()),
		}
	}
}

use std::sync::{Arc, Mutex};

use super::{Cache, Hosts, ResolverTokio};
