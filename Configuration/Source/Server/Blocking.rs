//! # Server::Blocking: the synchronous wrapper
//!
//! ## Contract
//!
//! - `Fn(<Catalog>, <Port>) -> Result<()>`: creates a temporary Tokio runtime
//!   and blocks on `Server::Serve::Fn(<Catalog>, <Port>)`.
//! - `MUST` propagate errors from runtime creation and serving as `Err`
//!   (mechanism: `?` on `Result`).
//!
//! ## Limits
//!
//! - A runtime is built and dropped per call; no serve logic or error of its
//!   own lives here.
//! - Blocks the calling thread for the life of the server: there is no way to
//!   stop it from this wrapper.

use anyhow::Result;

use hickory_server::zone_handler::Catalog;

/// Runs `Server::Serve::Fn` on a temporary Tokio runtime, blocking the
/// calling thread until the server ends.
///
/// # Errors
///
/// Returns `Err` when the Tokio runtime cannot be built or when
/// `Server::Serve::Fn` fails to bind or serve.
pub fn Fn(Catalog:Catalog, Port:u16) -> Result<()> {

	tokio::runtime::Runtime::new()?
		.block_on(super::Serve::Fn(Catalog, Port))?;

	Ok(())
}
