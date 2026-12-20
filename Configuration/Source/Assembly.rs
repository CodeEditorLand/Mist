//! # Mist::Assembly: the Mist Element's Composite assembly
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly!` declares `Name: "Mist"` with materials
//!   `Zone` (`Exchange::Route`), `Resolver` (`Exchange::Deliver`), `WebSocket`
//!   (`Exchange::Stream`) and `ForwardSecurity` (`Custody::Isolate`); requires
//!   `clock` and `socket`; provides `dns`.
//! - `MUST` place each material's operation inside its division; a material
//!   outside its division is refused by the assembly check (mechanism:
//!   `Element_Assembly!` expansion, exercised by `Test/Assembly.rs`).
//! - `MUST NOT` declare an unnamed material or a duplicate key (mechanism:
//!   `Element_Assembly!` validation).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the implementations live in
//!   `Zone`, `Resolver`, `WebSocket` and `ForwardSecurity`.

Compositional::Element_Assembly! {
	Name: "Mist",

	Materials: [
		("Zone", Exchange, "Route", "name", "address"),

		("Resolver", Exchange, "Deliver", "query", "answer"),

		("WebSocket", Exchange, "Stream", "message", "stream"),

		("ForwardSecurity", Custody, "Isolate", "name", "verdict")
	],

	Requires: ["clock", "socket"],

	Provides: ["dns"],
}
