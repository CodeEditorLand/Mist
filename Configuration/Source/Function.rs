//! # Mist::Function: crate-root DNS entry points
//!
//! ## Contract
//!
//! - Declares the crate-root leaves: `Port` (`Function::Port::Fn`),
//!   `Enabled_Value` (`Function::Enabled_Value::Fn`), `Enabled`
//!   (`Function::Enabled::Fn`), `DeliverStartupReport`
//!   (`Function::DeliverStartupReport::Fn`) and `Start`
//!   (`Function::Start::Fn`), plus the process-wide `DNSPort` cell
//!   (`Function::DNSPort::Const`).
//! - `MUST` keep each leaf in its own file: one function per leaf, with the
//!   port cell in its own leaf (mechanism: module layout).
//!
//! ## Limits
//!
//! - Without the `DNS` feature only `Port` exists (always `0`); the other
//!   leaves are `#[cfg(feature = "DNS")]` and not compiled.

#[cfg(feature = "DNS")]
pub mod DNSPort;

pub mod Port;

#[cfg(feature = "DNS")]
pub mod Enabled_Value;

#[cfg(feature = "DNS")]
pub mod Enabled;

#[cfg(feature = "DNS")]
pub(crate) mod DeliverStartupReport;

#[cfg(feature = "DNS")]
pub mod Start;
