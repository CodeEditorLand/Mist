//! # Tokio::MaxResponse: the accepted DNS message size
//!
//! ## Contract
//!
//! - `Const: usize = 4096`: the receive buffer size used by `UDPExchange::Fn`
//!   for one UDP reply.
//!
//! ## Limits
//!
//! - A datagram larger than 4096 bytes is cut by `recv`; when the received
//!   header carries the TC bit, `Exchange` retries the question over TCP. A cut
//!   reply without TC fails `hickory-proto` parsing rather than being silently
//!   accepted.

/// Maximum DNS message size accepted from the loopback server.
pub(super) const Const: usize = 4096;
