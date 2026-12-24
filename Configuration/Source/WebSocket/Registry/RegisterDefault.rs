//! # Registry::RegisterDefault: install the fallback handler
//!
//! ## Contract
//!
//! - `RegisterDefault(<Handler>)`: sets the fallback invoked for a method with
//!   no registration.
//!
//! ## Limits
//!
//! - Replaces any earlier fallback.

impl Struct {
	/// Registers the fallback invoked for a method with no registration.
	pub async fn RegisterDefault(&self, Handler:Fallback::Type) {
		*self.DefaultHandler.write().await = Some(Handler);
	}
}

use super::super::Fallback;
use super::Struct;
