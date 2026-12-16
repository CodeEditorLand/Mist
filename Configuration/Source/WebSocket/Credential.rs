//! # WebSocket::Credential: constant-time credential check
//!
//! ## What this is
//!
//! Compares a presented credential against the expected hex secret without
//! leaking where they differ: the loop always runs the full expected length and
//! a length mismatch fails through the same accumulator.
//!
//! ## What it refuses
//!
//! - An early return on the first differing byte, which would leak its
//!   position.

/// Compares a presented credential against the expected hex secret
/// in constant time.
///
/// The byte loop always runs over the full expected length so a
/// mismatch never leaks its position; a length mismatch also fails
/// via the same accumulator.
pub(crate) fn Fn(Candidate:&str, ExpectedHex:&str) -> bool {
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
