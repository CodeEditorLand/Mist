//! # Tokio::MaxAttempts: UDP attempts per question
//!
//! ## Contract
//!
//! - `Const: usize = 2`: `UDPExchange::Fn` sends the datagram at most twice,
//!   retrying only after `QueryTimeout::Const` elapses with no reply.
//!
//! ## Limits
//!
//! - No retry on a received but malformed or mismatched reply; those fail
//!   immediately. No exponential backoff or jitter.

/// Maximum UDP sends for one question.
pub(super) const Const: usize = 2;
