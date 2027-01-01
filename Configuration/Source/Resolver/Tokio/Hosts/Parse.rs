//! # Hosts::Parse: parse `/etc/hosts`-style text
//!
//! ## Contract
//!
//! - `Fn(<Content>) -> Table`: for every line, strips the `#` comment, parses
//!   the first field as an `IpAddr` and registers each following
//!   whitespace-separated hostname (trailing dots removed, lower-cased) with
//!   that address; invalid lines and duplicate address entries are skipped.
//!
//! ## Limits
//!
//! - No file reading, no aliases beyond the listed names and no rejection of
//!   syntactically odd but valid `IpAddr` values.

pub(crate) fn Fn(Content: &str) -> Table {
	let mut Parsed = Table::new();

	for Line in Content.lines() {
		let BeforeComment = match Line.split('#').next() {
			Some(Text) => Text,

			None => continue,
		};

		let mut Fields = BeforeComment.split_whitespace();

		let Some(AddressText) = Fields.next() else {
			continue;
		};

		let Ok(Address) = AddressText.parse::<IpAddr>() else {
			continue;
		};

		for Host in Fields {
			let Key = Host.trim_end_matches('.').to_ascii_lowercase();

			if Key.is_empty() {
				continue;
			}

			let Addresses = Parsed.entry(Key).or_insert_with(Vec::new);

			if !Addresses.contains(&Address) {
				Addresses.push(Address);
			}
		}
	}

	Parsed
}

use std::net::IpAddr;

use super::Table;
