//! # Tokio::Reply: classify one DNS reply and follow its CNAME chain
//!
//! ## Contract
//!
//! - `Fn(<Response>, <Question>) -> Result<Outcome>`: maps `NoError` to an
//!   `Answer`, `NXDomain` to `NxDomain`, `Refused` to `Refused` and every other
//!   response code to `Err`.
//! - `Extract` follows `CNAME` records in the answer section starting at
//!   `<Question>` (case-insensitively) until a name owns at least one `A` or
//!   `AAAA` record. The returned `Answer` carries those addresses (port `0`,
//!   deduplicated in answer order), `Follow = None`, and the minimum TTL across
//!   the reply's answer records.
//! - When the chain ends at a name with no addresses, `Follow` is that
//!   canonical name if at least one CNAME was followed, so the caller can issue
//!   the next query; otherwise `Follow` is `None` (NODATA).
//! - `MUST` reject a CNAME loop (a revisited name, including a self-loop) and a
//!   chain longer than `MaxCnameHops::Const` as `Err`.
//!
//! ## Limits
//!
//! - Only the answer section is consulted; glue in `additionals` is ignored.
//! - DNSSEC records (`RRSIG`, `DNSKEY`, `DS`) are not inspected or validated.
//! - The minimum TTL is conservative across every answer record in the reply,
//!   including unrelated records, and is `0` when the answer section is empty.

pub(super) fn Fn(Response: &Message, Question: &Name) -> Result<Outcome> {
	match Response.metadata.response_code {
		ResponseCode::NoError => {
			Ok(Outcome::Answer(Extract(Response, Question)?))
		},

		ResponseCode::NXDomain => Ok(Outcome::NxDomain),

		ResponseCode::Refused => Ok(Outcome::Refused),

		Code => {
			Err(anyhow!(
				"DNS response for {} failed: {Code:?}",
				Question.to_ascii()
			))
		},
	}
}

fn Extract(Response: &Message, Question: &Name) -> Result<Answer> {
	let Origin = Question.to_lowercase();

	let mut Current = Origin.clone();

	let mut Visited: Vec<Name> = vec![Current.clone()];

	let mut Hops = 0usize;

	loop {
		let mut Addresses: Vec<SocketAddr> = Vec::new();

		for Record in Response.answers.iter() {
			if Record.name().to_lowercase() != Current {
				continue;
			}

			match &Record.data {
				RData::A(Address) => {
					let Candidate = SocketAddr::new(IpAddr::V4(Address.0), 0);

					if !Addresses.contains(&Candidate) {
						Addresses.push(Candidate);
					}
				},

				RData::AAAA(Address) => {
					let Candidate = SocketAddr::new(IpAddr::V6(Address.0), 0);

					if !Addresses.contains(&Candidate) {
						Addresses.push(Candidate);
					}
				},

				_ => {},
			}
		}

		if !Addresses.is_empty() {
			return Ok(Answer {
				Addresses,
				Follow: None,
				Ttl: MinTtl(Response),
			});
		}

		let mut Target: Option<Name> = None;

		for Record in Response.answers.iter() {
			if Record.name().to_lowercase() != Current {
				continue;
			}

			if let RData::CNAME(Canonical) = &Record.data {
				Target = Some(Canonical.0.to_lowercase());

				break;
			}
		}

		let Some(Next) = Target else {
			let Follow = if Current != Origin { Some(Current) } else { None };

			return Ok(Answer {
				Addresses: Vec::new(),
				Follow,
				Ttl: MinTtl(Response),
			});
		};

		Hops += 1;

		if Hops > MaxCnameHops::Const {
			return Err(anyhow!(
				"CNAME chain for {} exceeds {} hops",
				Origin.to_ascii(),
				MaxCnameHops::Const
			));
		}

		if Visited.contains(&Next) {
			return Err(anyhow!(
				"CNAME loop for {} at {}",
				Origin.to_ascii(),
				Next.to_ascii()
			));
		}

		Visited.push(Next.clone());

		Current = Next;
	}
}

fn MinTtl(Response: &Message) -> Duration {
	Response
		.answers
		.iter()
		.map(|Record| Duration::from_secs(u64::from(Record.ttl())))
		.min()
		.unwrap_or(Duration::ZERO)
}

/// Classification of one reply's response code.
#[derive(Debug)]
pub(super) enum Outcome {
	/// `NoError`: the answer section was examined for addresses and CNAMEs.
	Answer(Answer),

	/// `NXDomain`: the name does not exist.
	NxDomain,

	/// `Refused`: the server declined to answer.
	Refused,
}

/// Addresses, optional next CNAME target and minimum answer TTL of a reply.
#[derive(Debug)]
pub(super) struct Answer {
	/// `A`/`AAAA` addresses owned by the end of the in-reply CNAME chain.
	pub(super) Addresses: Vec<SocketAddr>,

	/// Next name to query when a CNAME ended without addresses in this reply.
	pub(super) Follow: Option<Name>,

	/// Minimum TTL across the reply's answer records; `0` when empty.
	pub(super) Ttl: Duration,
}

use std::{
	net::{IpAddr, SocketAddr},
	time::Duration,
};

use anyhow::{Result, anyhow};
use hickory_proto::{
	op::{Message, ResponseCode},
	rr::{Name, RData},
};

use super::MaxCnameHops;
