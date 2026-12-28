//! # Integration::NonEditorLandNamesAreRefused: the catalog holds exactly the editor.land zone

/// The zone boundary is the only forward policy Mist enforces: the catalog
/// holds exactly one handler, for `editor.land.`, so `Catalog::find` - the
/// decision point `Catalog::lookup` uses to answer or `REFUSED` - resolves
/// every name inside that zone and no name outside it.
///
/// The names below are chosen so that a substring test could not pass them:
/// `editor.land.example.com.` merely contains the zone name, and
/// `noteditor.land.` merely ends with the zone name.
#[test]
fn Fn() {

	let catalog = Server::Build::Fn().expect("Failed to build catalog");

	for allowed in ["editor.land.", "www.editor.land.", "sidecar.editor.land."]
	{
		assert!(
			catalog
				.find(&LowerName::from(Name::from_ascii(allowed).unwrap()))
				.is_some(),

			"{allowed} must be served by the editor.land zone"
		);
	}

	for refused in [
		"example.com.",

		"update.example.com.",

		"editor.land.example.com.",

		"noteditor.land.",
	] {
		assert!(
			catalog
				.find(&LowerName::from(Name::from_ascii(refused).unwrap()))
				.is_none(),

			"{refused} must have no zone handler and be REFUSED"
		);
	}
}

use Mist::Server;

use hickory_proto::rr::{LowerName, Name};
