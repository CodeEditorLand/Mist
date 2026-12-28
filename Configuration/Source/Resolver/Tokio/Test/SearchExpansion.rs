//! # Tokio::Test::SearchExpansion: relative-name candidates and dedup

#[test]
fn Fn() {

	let Domains = vec!["corp.test".to_string(), "lan".to_string()];

	assert_eq!(
		Search::Fn("host", &Domains),

		vec![
			"host.corp.test.".to_string(),

			"host.lan.".to_string(),

			"host.".to_string(),
		]
	);

	assert_eq!(
		Search::Fn("host.example", &Domains),

		vec![
			"host.example.".to_string(),

			"host.example.corp.test.".to_string(),

			"host.example.lan.".to_string(),
		]
	);

	assert_eq!(Search::Fn("host.", &Domains), vec!["host.".to_string()]);

	assert_eq!(Search::Fn("host", &[]), vec!["host.".to_string()]);

	assert_eq!(
		Search::Fn(
			"  host  ",

			&[
				"corp.test.".to_string(),

				".".to_string(),

				"CORP.test".to_string(),
			]
		),

		vec!["host.corp.test.".to_string(), "host.".to_string()]
	);

	assert!(Search::Fn("   ", &Domains).is_empty());

	assert!(Search::Fn("", &Domains).is_empty());
}

use super::super::Search;
