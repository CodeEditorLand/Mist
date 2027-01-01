//! # Tokio::ResolveRecords: typed DNS record lookup
//!
//! ## Contract
//!
//! - `ResolveRecords(<NameText>, <Kind>) -> Result<Vec<Record>>`: sends a
//!   question of type `<Kind>` for the FQDN form of `<NameText>` to the
//!   loopback server through `Exchange` (UDP retry + TCP fallback on TC).
//! - `NoError` returns the answer records whose owner equals the current name
//!   (case-insensitively) and whose type is `<Kind>`; `<Kind>` `ANY` returns
//!   every answer owned by the current name.
//! - When no matching record exists and `<Kind>` is not `CNAME`, a `CNAME`
//!   owned by the current name is followed and the question is repeated for the
//!   canonical target, up to `MaxCnameHops::Const` redirects with loop
//!   rejection. `NXDomain`, `Refused` and NODATA yield an empty list; any other
//!   response code or transport/protocol failure is `Err`.
//!
//! ## Limits
//!
//! - Literal name only: no search expansion and no hosts override. Records are
//!   returned as parsed by `hickory-proto` in answer order without caching or
//!   DNSSEC validation; `additionals` and `authorities` are not returned.

impl ResolverTokio {

	/// Resolves records of `Kind` for `NameText` through the loopback server.
	///
	/// # Errors
	///
	/// Returns `Err` when the name cannot be encoded, when the loopback
	/// server times out over UDP and TCP, when a reply is malformed or
	/// mismatched, when a CNAME chain loops or exceeds its bound, or when the
	/// server returns a response code other than `NoError`, `NXDomain` or
	/// `Refused`.
	pub async fn ResolveRecords(
		&self,

		NameText:&str,

		Kind:RecordType,
	) -> Result<Vec<Record>> {
		let Domain = if NameText.ends_with('.') {
			NameText.to_string()
		} else {
			format!("{NameText}.")
		};

		let mut Current = Name::from_ascii(&Domain)?.to_lowercase();

		let mut Visited:Vec<Name> = vec![Current.clone()];

		let mut Redirects = 0usize;

		loop {
			let Response = self.Exchange(&Current, Kind).await?;

			match Response.metadata.response_code {
				ResponseCode::NoError => {},

				ResponseCode::NXDomain | ResponseCode::Refused => {
					return Ok(Vec::new());
				},

				Code => {
					return Err(anyhow!(
						"DNS query for {} failed: {Code:?}",

						Current.to_ascii()
					));
				},
			}

			let Matching:Vec<Record> = Response
				.answers
				.iter()
				.filter(|Record| {
					(Kind == RecordType::ANY || Record.record_type() == Kind)

						&& Record.name().to_lowercase() == Current
				})
				.cloned()
				.collect();

			if !Matching.is_empty() {
				return Ok(Matching);
			}

			if Kind == RecordType::CNAME {
				return Ok(Vec::new());
			}

			let Target:Option<Name> =
				Response.answers.iter().find_map(|Record| {
					if Record.name().to_lowercase() != Current {
						return None;
					}

					match &Record.data {
						RData::CNAME(Canonical) => {
							Some(Canonical.0.to_lowercase())
						},

						_ => None,
					}
				});

			let Some(Next) = Target else {
				return Ok(Vec::new());
			};

			Redirects += 1;

			if Redirects > MaxCnameHops::Const {
				return Err(anyhow!(
					"CNAME chain for {Domain} exceeds {} redirects",

					MaxCnameHops::Const
				));
			}

			if Visited.contains(&Next) {
				return Err(anyhow!(
					"CNAME loop for {Domain} at {}",

					Next.to_ascii()
				));
			}

			Visited.push(Next.clone());

			Current = Next;
		}
	}
}

use anyhow::{Result, anyhow};

use hickory_proto::{
	op::ResponseCode,
	rr::{Name, RData, Record, RecordType},
};

use super::{MaxCnameHops, ResolverTokio};
