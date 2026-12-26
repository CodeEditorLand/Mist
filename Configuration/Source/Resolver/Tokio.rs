//! # Resolver::Tokio: the loopback DNS client resolver
//!
//! ## Contract
//!
//! - `Struct` holds the port of Mist's own DNS server on `127.0.0.1` and
//!   implements `reqwest::dns::Resolve`; its methods live in child leaves
//!   (`New`, `Port`, `ResolveName`, `ImplResolve`) and its two private limits
//!   in `MaxResponse` and `QueryTimeout`.
//! - `New(<Port>) -> Struct`: builds a resolver that queries `127.0.0.1:<Port>`
//!   over UDP.
//! - `ResolveName(<Name>) -> Result<Vec<SocketAddr>>`: sends an A query for
//!   `<Name>` to the loopback server, parses the reply with `hickory-proto` and
//!   returns the `A`/`AAAA` answers as `SocketAddr`s with port `0`.
//! - `resolve(<Name>) -> Resolving`: `reqwest::dns::Resolve` adapter over
//!   `ResolveName`; `NoError` yields its addresses, `NXDomain`/`Refused` yield
//!   an empty iterator so `reqwest` can fall through to system resolution, and
//!   transport or server failures are returned as errors.
//! - `MUST NOT` contact any address other than `127.0.0.1:<Port>`: the socket
//!   connects to the loopback address built in `ResolveName` (mechanism:
//!   `SocketAddr::new` + `UdpSocket::connect`).
//!
//! ## Limits
//!
//! - Queries are A-record UDP only: no AAAA/ANY lookup, no TCP fallback for a
//!   truncated reply, no retry, and no DNSSEC validation is performed here.
//! - The timeout is a fixed 2 seconds; a slow or unreachable server surfaces as
//!   an error rather than an empty answer.

mod ImplResolve;

mod MaxResponse;

mod New;

mod Port;

mod QueryTimeout;

mod ResolveName;

/// Loopback DNS resolver targeting Mist's own server on `127.0.0.1:<Port>`.
#[derive(Clone, Debug)]
pub struct Struct {

	/// Port Mist's DNS server is listening on.
	Port:u16,
}
