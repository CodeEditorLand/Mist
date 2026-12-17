//! # Mist::Assembly: the Mist Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Mist: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Mist into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Backplane::Element_Assembly! {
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
