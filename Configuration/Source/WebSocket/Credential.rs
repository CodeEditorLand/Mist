//! # WebSocket::Credential: constant-time credential check
//!
//! ## Contract
//!
//! - `Fn(<Candidate>, <ExpectedHex>) -> bool`: compares a presented credential
//!   against the expected hex secret.
//! - `MUST NOT` return early on the first differing byte: the loop always runs
//!   over the full expected length and a length mismatch folds into the same
//!   accumulator (mechanism: `usize` XOR/OR accumulator).
//!
//! ## Limits
//!
//! - Covers this function's byte loop only; no claim is made about compiler or
//!   hardware reordering at the call site.

/// Compares a presented credential against the expected hex secret
/// in constant time.
///
/// The byte loop always runs over the full expected length so a
/// mismatch never leaks its position; a length mismatch also fails
/// via the same accumulator.
pub(crate) fn Fn(Candidate: &str, ExpectedHex: &str) -> bool {
	let CandidateBytes = Candidate.as_bytes();

	let ExpectedBytes = ExpectedHex.as_bytes();

	let mut Difference = CandidateBytes.len() ^ ExpectedBytes.len();

	for (Index, Expected) in ExpectedBytes.iter().enumerate() {
		Difference |= usize::from(
			CandidateBytes.get(Index).copied().unwrap_or(0) ^ Expected,
		);
	}

	Difference == 0
}
