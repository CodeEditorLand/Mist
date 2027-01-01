//! # Template: the Element index card for Mist
//!
//! ## Contract
//!
//! - `Emoji: &str = "🌫️"`: the emoji the index card leads with.
//! - `Template(<Model>) -> impl View + use<'_>`: renders `"🌫️
//!   [**<Name>**](<URL>)"` through Topcoat's `view!` from
//!   `TemplateCore::Model::TemplateCoreModelRow`.
//! - `MUST` take the name and link from the model: neither is typed in this
//!   file (mechanism: type; only `Emoji` is a literal).
//! - `MUST` export one entry: `Template` is the single card function
//!   (mechanism: one `pub fn` in the file).
//!
//! ## Limits
//!
//! - Escaping is Topcoat's: interpolated name and URL are escaped by `view!`;
//!   the literal link markup is not sanitised.
//! - Not a module of the `Mist` library: this file is not declared in
//!   `Library.rs` and is collected by `Maintain Template` through
//!   `Grammar::Template!`.
//!
//! Because: the Element owns the shape of its own entry, and `Maintain
//! Template` writes the index, so the Element never edits the index by hand.

/// The emoji this Element's index card leads with.
pub const Emoji: &str = "🌫️";

/// Render this Element's index card.
pub fn Template(Model: &Model) -> impl View + use<'_> {

	let cx = Cx::new();

	view! {
		(Emoji) " [**" (Model.Name.clone()) "**](" (Model.URL.clone()) ")"
	}
}

use topcoat::{
	context::Cx,
	view::{View, view},
};

use ::TemplateCore::Model::TemplateCoreModelRow as Model;
