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

use Backplane::Backplane as Graph_Type;
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Mist implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New("Zone", Division::Exchange, "Route", "name", "address"),
		Material::New(
			"Resolver",
			Division::Exchange,
			"Deliver",
			"query",
			"answer",
		),
		Material::New(
			"WebSocket",
			Division::Exchange,
			"Stream",
			"message",
			"stream",
		),
		Material::New(
			"ForwardSecurity",
			Division::Custody,
			"Isolate",
			"name",
			"verdict",
		),
	]
}

/// The Division/Operation address of each material Mist implements.
pub fn Addresses() -> Vec<String> { Materia::Addresses(&Materials()) }

/// Mist's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	Declaration_Type::From_Materials(
		"Mist",
		&Materials(),
		&["clock", "socket"],
		&["dns"],
	)
}

/// Fold Mist's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let Declaration = Declaration();

	let Out = Backplane::Assembly_Graph(
		&Declaration.Name,
		&Declaration.Materials,
		&Declaration.Requires,
		&Declaration.Provides,
	)
	.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}
