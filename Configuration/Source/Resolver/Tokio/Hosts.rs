//! # Tokio::Hosts: the opt-in `/etc/hosts`-style table
//!
//! ## Contract
//!
//! - `Table` maps a lower-cased hostname without a trailing dot to the
//!   addresses listed for it, in file order.
//! - `Parse::Fn(<Content>) -> Table`: parses lines of `<address> <name>
//!   [<alias> ...]`, ignoring blank lines, `#` comments, invalid addresses and
//!   duplicate address entries for one name.
//! - `Lookup::Fn(<Table>, <NameText>) -> Option<Vec<SocketAddr>>`: matches the
//!   trimmed, lower-cased name with any trailing dots removed and returns its
//!   addresses with port `0`, or `None` when the name is absent.
//!
//! ## Limits
//!
//! - Text only: no file I/O, no include directives, no hostname canonical
//!   validation and no search-domain suffixing of hosts names.

pub(super) mod Lookup;

pub(super) mod Parse;

/// Hosts table keyed by lower-cased hostname without a trailing dot.
pub(crate) type Table = BBTreeMap<String, Vec<IpAddr>>;

use std::net::IpAddr;

use bbtree::unsync::BBTreeMap;
