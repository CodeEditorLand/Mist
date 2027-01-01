//! # Tokio::QueryTimeout: the fixed UDP query timeout
//!
//! ## Contract
//!
//! - `Const: Duration = 2 s`: the timeout `UDPExchange::Fn` applies to each UDP
//!   attempt and `TCPExchange::Fn` applies to each TCP connect, write,
//!   length-prefix read and body read.
//!
//! ## Limits
//!
//! - Fixed at 2 seconds per attempt or phase; a CNAME chain and a TCP fallback
//!   can consume several multiples of it. There is no backoff or overall
//!   deadline for the whole lookup.

/// Fixed UDP query timeout.
pub(super) const Const: Duration = Duration::from_secs(2);

use std::time::Duration;
