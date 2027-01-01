//! # Tokio::Test::HostsParsing: `/etc/hosts` comments, aliases, IPv6 and lookup

#[test]
fn Fn() {

	let Content = [
		"# leading comment",

		"127.0.0.1 localhost localhost.localdomain # inline",

		"::1 ip6-localhost ip6-loopback",

		"10.0.0.5 printer printer.corp.test",

		"not-an-address ignored.test",

		"192.0.2.9 duplicate.test duplicate.test",

		"",
	]
	.join("\n");

	let Table = Hosts::Parse::Fn(&Content);

	assert_eq!(
		Table.get("localhost").unwrap(),

		&vec![IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))]
	);

	assert_eq!(
		Table.get("localhost.localdomain").unwrap(),

		&vec![IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))]
	);

	assert_eq!(
		Table.get("ip6-loopback").unwrap(),

		&vec![IpAddr::V6(Ipv6Addr::LOCALHOST)]
	);

	assert!(Table.get("ignored.test").is_none());

	assert_eq!(Table.get("duplicate.test").unwrap().len(), 1);

	assert_eq!(
		Hosts::Lookup::Fn(&Table, "PRINTER.CORP.TEST."),

		Some(vec![SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 5)), 0)])
	);

	assert_eq!(Hosts::Lookup::Fn(&Table, "missing.test"), None);
}

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use super::super::Hosts;
