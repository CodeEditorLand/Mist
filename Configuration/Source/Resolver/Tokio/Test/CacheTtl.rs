//! # Tokio::Test::CacheTtl: expiry, non-cacheable answers and capacity eviction

#[test]
fn Fn() {

	let Now = Hosted::Time::System_Clock::Instant_Now();

	let Addresses =
		vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 0)];

	let mut Table = Table::new();

	assert!(Get::Fn(&Table, "a.test.", Now).is_none());

	Put::Fn(
		&mut Table,

		"a.test.".to_string(),

		Addresses.clone(),

		Duration::from_secs(30),

		Now,
	);

	assert_eq!(Get::Fn(&Table, "a.test.", Now), Some(Addresses.clone()));

	assert_eq!(
		Get::Fn(&Table, "a.test.", Now + Duration::from_secs(29)),

		Some(Addresses.clone())
	);

	assert!(
		Get::Fn(&Table, "a.test.", Now + Duration::from_secs(30)).is_none()
	);

	assert!(
		Get::Fn(&Table, "a.test.", Now + Duration::from_secs(31)).is_none()
	);

	Put::Fn(
		&mut Table,

		"zero.test.".to_string(),

		Addresses.clone(),

		Duration::ZERO,

		Now,
	);

	assert!(Get::Fn(&Table, "zero.test.", Now).is_none());

	Put::Fn(
		&mut Table,

		"empty.test.".to_string(),

		Vec::new(),

		Duration::from_secs(30),

		Now,
	);

	assert!(Get::Fn(&Table, "empty.test.", Now).is_none());

	Put::Fn(
		&mut Table,

		"b.test.".to_string(),

		Addresses.clone(),

		Duration::from_secs(10),

		Now,
	);

	assert_eq!(Table.len(), 2);

	Put::Fn(
		&mut Table,

		"c.test.".to_string(),

		Addresses.clone(),

		Duration::from_secs(60),

		Now + Duration::from_secs(20),
	);

	assert!(
		Get::Fn(&Table, "b.test.", Now + Duration::from_secs(20)).is_none()
	);

	assert_eq!(
		Get::Fn(&Table, "c.test.", Now + Duration::from_secs(20)),

		Some(Addresses.clone())
	);

	assert_eq!(Table.len(), 2);

	let mut Full = Table::new();

	for Index in 0..MaxCacheEntries::Const {
		Put::Fn(
			&mut Full,

			format!("host{Index}.test."),

			Addresses.clone(),

			Duration::from_secs(100 + Index as u64),

			Now,
		);
	}

	assert_eq!(Full.len(), MaxCacheEntries::Const);

	Put::Fn(
		&mut Full,

		"new.test.".to_string(),

		Addresses.clone(),

		Duration::from_secs(1000),

		Now,
	);

	assert_eq!(Full.len(), MaxCacheEntries::Const);

	assert!(Get::Fn(&Full, "host0.test.", Now).is_none());

	assert!(Get::Fn(&Full, "new.test.", Now).is_some());

	assert!(
		Get::Fn(
			&Full,

			&format!("host{}.test.", MaxCacheEntries::Const - 1),

			Now
		)
		.is_some()
	);
}

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr},
	time::Duration,
};

use super::super::{
	Cache::{Get, Put, Table},
	MaxCacheEntries,
};
