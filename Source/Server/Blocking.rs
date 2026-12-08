//! # Server::Blocking: the synchronous wrapper
//!
//! ## What this is
//!
//! Creates a temporary Tokio runtime and runs `Server::Serve::Fn` on it, for
//! threads that do not manage their own runtime.
//!
//! ## What it refuses
//!
//! - A second serve path: every error is `Server::Serve::Fn`'s.

use anyhow::Result;
use hickory_server::zone_handler::Catalog;

pub fn Fn(Catalog:Catalog, Port:u16) -> Result<()> {
	let Runtime = tokio::runtime::Runtime::new()?;

	Runtime.block_on(super::Serve::Fn(Catalog, Port))?;

	Ok(())
}
