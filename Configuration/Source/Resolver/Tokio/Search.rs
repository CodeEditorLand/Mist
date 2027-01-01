//! # Tokio::Search: expand a name against search domains
//!
//! ## Contract
//!
//! - `Fn(<NameText>, <SearchDomains>) -> Vec<String>`: returns the candidate
//!   FQDNs to try, in order, with duplicates removed case-insensitively.
//! - An absolute name (trailing dot) is returned alone. A relative name that
//!   already contains a dot is tried literally first, then with each non-empty
//!   search suffix; a single-label relative name is tried with each suffix
//!   first and then literally. Empty/whitespace input yields no candidates.
//!
//! ## Limits
//!
//! - No `ndots` tuning, no `resolv.conf` reading and no total candidate cap:
//!   the caller supplies the suffix list and every suffix is tried.

pub(super) fn Fn(NameText: &str, SearchDomains: &[String]) -> Vec<String> {
	let Trimmed = NameText.trim();

	if Trimmed.is_empty() {
		return Vec::new();
	}

	if Trimmed.ends_with('.') {
		return vec![Trimmed.to_string()];
	}

	let Dotted = Trimmed.contains('.');

	let mut Candidates: Vec<String> = Vec::new();

	if Dotted {
		Push(&mut Candidates, format!("{Trimmed}."));
	}

	for Domain in SearchDomains {
		let Suffix = Domain.trim().trim_matches('.');

		if Suffix.is_empty() {
			continue;
		}

		Push(&mut Candidates, format!("{Trimmed}.{Suffix}."));
	}

	if !Dotted {
		Push(&mut Candidates, format!("{Trimmed}."));
	}

	Candidates
}

fn Push(Candidates: &mut Vec<String>, Candidate: String) {
	if !Candidates
		.iter()
		.any(|Existing| Existing.eq_ignore_ascii_case(&Candidate))
	{
		Candidates.push(Candidate);
	}
}
