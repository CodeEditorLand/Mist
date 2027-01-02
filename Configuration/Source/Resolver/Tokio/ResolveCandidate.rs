//! # Tokio::ResolveCandidate: resolve one FQDN with cache, A/AAAA and CNAMEs
//!
//! ## Contract
//!
//! - `ResolveCandidate(&self, <Domain>) -> Result<Vec<SocketAddr>>`: returns a
//!   live cache entry for the lower-cased FQDN when present; otherwise loops
//!   over the current canonical name, sending an `A` question and (unless the
//!   `A` reply redirected through a CNAME) an `AAAA` question through
//!   `Exchange`.
//! - `NXDomain`/`Refused` from the `A` question returns an empty list. For a
//!   `NoError` reply, `Reply::Fn` yields addresses and/or a CNAME target to
//!   follow; `A` and `AAAA` addresses are merged in that order with duplicates
//!   removed. A missing `A` answer is still checked for `AAAA` addresses, and
//!   an `AAAA` transport/protocol error is ignored only when the `A` reply
//!   already supplied addresses.
//! - A CNAME target with no addresses restarts the loop at that name; more than
//!   `MaxCnameHops::Const` cross-reply redirects or a revisited name is `Err`.
//! - Positive addresses are cached under the original lower-cased FQDN for the
//!   minimum TTL seen across the contributing `A`/`AAAA` replies, including
//!   replies that carried CNAMEs. A TTL of `0` is not cached; empty answers are
//!   never cached.
//!
//! ## Limits
//!
//! - `A` then `AAAA` are sequential. Only positive address answers are cached
//!   (no negative caching); the cache key is the queried name, so a later
//!   lookup of the CNAME target itself starts a fresh lookup. DNSSEC is not
//!   validated.

impl ResolverTokio {
	/// Resolves one FQDN candidate through the loopback server.
	pub(super) async fn ResolveCandidate(
		&self,

		Domain: &str,
	) -> Result<Vec<SocketAddr>> {
		let Key = Domain.to_ascii_lowercase();

		if let Some(Addresses) = {
			let Table = self
				.Cache
				.lock()
				.map_err(|_| anyhow!("DNS cache lock is poisoned"))?;

			Cache::Get::Fn(
				&Table,
				&Key,
				Hosted::Time::System_Clock::System_Clock::Instant_Now(),
			)
		} {
			return Ok(Addresses);
		}

		let mut Current = Name::from_ascii(Domain)?.to_lowercase();

		let mut Visited: Vec<Name> = vec![Current.clone()];

		let mut Redirects = 0usize;

		let mut TtlBound = Duration::MAX;

		loop {
			let AResponse = self.Exchange(&Current, RecordType::A).await?;

			let AOutcome = Reply::Fn(&AResponse, &Current)?;

			let mut Addresses: Vec<SocketAddr> = Vec::new();

			let mut Follow: Option<Name> = None;

			match AOutcome {
				Reply::Outcome::NxDomain | Reply::Outcome::Refused => {
					return Ok(Vec::new());
				},

				Reply::Outcome::Answer(Answer) => {
					Addresses.extend(Answer.Addresses);

					Follow = Answer.Follow;

					if !Addresses.is_empty() || Follow.is_some() {
						TtlBound = TtlBound.min(Answer.Ttl);
					}
				},
			}

			if Follow.is_none() {
				match self.Exchange(&Current, RecordType::AAAA).await {
					Ok(AAAAResponse) => {
						match Reply::Fn(&AAAAResponse, &Current) {
							Ok(Reply::Outcome::Answer(AAAAAnswer)) => {
								if !AAAAAnswer.Addresses.is_empty() {
									for Address in AAAAAnswer.Addresses {
										if !Addresses.contains(&Address) {
											Addresses.push(Address);
										}
									}

									TtlBound = TtlBound.min(AAAAAnswer.Ttl);
								} else if Addresses.is_empty()
									&& AAAAAnswer.Follow.is_some()
								{
									Follow = AAAAAnswer.Follow;

									TtlBound = TtlBound.min(AAAAAnswer.Ttl);
								}
							},

							Ok(Reply::Outcome::NxDomain)
							| Ok(Reply::Outcome::Refused) => {},

							Err(Error) => {
								if Addresses.is_empty() {
									return Err(Error);
								}
							},
						}
					},

					Err(Error) => {
						if Addresses.is_empty() {
							return Err(Error);
						}
					},
				}
			}

			if !Addresses.is_empty() {
				if TtlBound != Duration::MAX {
					if let Ok(mut Table) = self.Cache.lock() {
						Cache::Put::Fn(
							&mut Table,
							Key.clone(),
							Addresses.clone(),
							TtlBound,
							Hosted::Time::System_Clock::System_Clock::Instant_Now(),
						);
					}
				}

				return Ok(Addresses);
			}

			let Some(Target) = Follow else {
				return Ok(Vec::new());
			};

			Redirects += 1;

			if Redirects > MaxCnameHops::Const {
				return Err(anyhow!(
					"CNAME chain for {Domain} exceeds {} redirects",
					MaxCnameHops::Const
				));
			}

			if Visited.contains(&Target) {
				return Err(anyhow!(
					"CNAME loop for {Domain} at {}",
					Target.to_ascii()
				));
			}

			Visited.push(Target.clone());

			Current = Target;
		}
	}
}

use std::{net::SocketAddr, time::Duration};

use anyhow::{Result, anyhow};
use hickory_proto::rr::{Name, RecordType};

use super::{Cache, MaxCnameHops, Reply, ResolverTokio};
