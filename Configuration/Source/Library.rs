//! # Mist::Library: private DNS for local-first networking
//!
//! ## Contract
//!
//! - Crate root: declares `Template` (`#[macro_use]`), `Assembly`, `Boundary`
//!   and `Function` always; `Function` carries the crate-root entry points
//!   (`Function::Port::Fn`, `Function::Start::Fn`, `Function::Enabled::Fn`,
//!   `Function::Enabled_Value::Fn`, `Function::DeliverStartupReport::Fn`,
//!   `Function::DNSPort::Const`); the `DNS` feature adds `Server`, `Zone`,
//!   `Resolver`, `ForwardSecurity` and the `#[cfg(test)]` module `Test`; the
//!   `WebSocket` feature adds the `WebSocket` transport.
//! - `Function::Start::Fn(<PreferredPort>) -> Result<u16>`: refuses unless
//!   `Function::Enabled::Fn` holds (`MistDNS=Enabled` in the runtime
//!   environment), then binds UDP on `127.0.0.1:<PreferredPort>` (falls back to
//!   an OS-assigned ephemeral port), binds TCP on the same port, builds the
//!   catalog through `Server::Build::Fn`, spawns the server on a detached
//!   thread, sets `Function::DNSPort::Const` and returns the bound port.
//! - `Function::Port::Fn() -> u16`: the bound port, or `0` before start (and
//!   always `0` without the `DNS` feature).
//! - `Function::Enabled::Fn() -> bool`: reads `MistDNS` (runtime env first,
//!   then the compile-time value) and accepts `Enabled`, `1`, `true` or `On`.
//! - `MUST NOT` start twice: a second `Function::Start::Fn` returns `Err`
//!   (mechanism: `match DNSPort::Const.get()` + `Result`).
//! - `MUST` report success only after both sockets are registered:
//!   `Function::Start::Fn` blocks on `Receiver::recv` and returns `Err` on bind
//!   failure, port `0`, a build failure, or a sender dropped before reporting
//!   (mechanism: `mpsc` channel + `Result`).
//! - `Function::DeliverStartupReport::Fn` logs an undeliverable report when
//!   the start receiver is gone (mechanism: `match Sender.send`).
//!
//! ## Limits
//!
//! - Without the `DNS` feature no DNS server, hickory dependency or zone
//!   handler is compiled; the feature is off by default and meant for tests and
//!   opt-in dev runs.
//! - `Function::DNSPort::Const` is process-wide and write-once; the detached
//!   server has no shutdown handle and ends only with the process.
//! - The preferred port is a request, not a guarantee: the OS may assign
//!   another port, and the returned value is the bound one.
//!
//! Because: the server runs on a detached thread that reports the real bound
//! port over a channel, so start can never advertise success for an unbound
//! socket.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

// Public module exports (PascalCase per project convention)
#[macro_use]
pub mod Template;

pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

/// Crate-root DNS entry points and the process-wide port cell.
pub mod Function;

#[cfg(feature = "DNS")]
pub mod Server;

#[cfg(feature = "DNS")]
pub mod Zone;

#[cfg(feature = "DNS")]
pub mod Resolver;

#[cfg(feature = "DNS")]
pub mod ForwardSecurity;

// WebSocket transport for the Sky↔Cocoon extension-API path
#[cfg(feature = "WebSocket")]
pub mod WebSocket;

#[cfg(all(test, feature = "DNS"))]
mod Test;
