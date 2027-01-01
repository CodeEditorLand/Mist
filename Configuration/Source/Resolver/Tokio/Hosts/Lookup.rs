//! # Hosts::Lookup: find a name in the hosts table
//!
//! ## Contract
//!
//! - `Fn(<Table>, <NameText>) -> Option<Vec<SocketAddr>>`: trims `<NameText>`,
//!   removes trailing dots, lower-cases it and returns the table's addresses as
//!   `SocketAddr`s with port `0`; `None` when the name is absent.
//!
//! ## Limits
//!
//! - Exact name only: no wildcard, search suffix or CNAME handling.

pub(crate) fn Fn(Table: &Table, NameText: &str) -> Option<Vec<SocketAddr>> {
	let Key = NameText.trim().trim_end_matches('.').to_ascii_lowercase();

	let Addresses = Table.get(&Key)?;

	Some(Addresses.iter().map(|Address| SocketAddr::new(*Address, 0)).collect())
}

use std::net::SocketAddr;

use super::Table;
