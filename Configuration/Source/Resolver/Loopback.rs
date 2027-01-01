//! # Resolver::Loopback: the in-zone short-circuit
//!
//! ## Contract
//!
//! - `ResolverLoopback` implements `reqwest::dns::Resolve`; its methods live in child
//!   leaves (`New`, `ImplResolve`).
//! - `New(<ReservedPort>) -> Struct`: builds the resolver; the port is reserved
//!   and unused.
//! - `resolve(<Name>) -> Resolving`: returns `[127.0.0.1:0]` for `editor.land`
//!   or a name ending in `.editor.land` (ASCII case-insensitive, as DNS names
//!   are), and an empty iterator otherwise (mechanism: `match`).
//! - `MUST NOT` forward an out-of-zone name: that arm yields no address, so
//!   `reqwest` falls through to the system resolver (mechanism: `match`).
//!
//! ## Limits
//!
//! - The in-zone answer is the constant `127.0.0.1:0`: no server is consulted
//!   and the port plays no part in the result.

mod ImplResolve;

mod New;

/// Resolver that short-circuits `editor.land` names to loopback.
pub struct ResolverLoopback;
