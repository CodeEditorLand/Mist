//! # Test::DeliverStartupReportWithoutReceiver: a vanished caller does not panic or silently drop the report

// A vanished `start()` caller must not turn the report into a panic or a
// silent drop: the helper is the only thing between an undeliverable
// error and no signal at all.
#[test]
fn Fn() {

	let (Sender, Receiver) = mpsc::channel::<Result<u16>>();

	drop(Receiver);

	DeliverStartupReport::Fn(
		&Sender,

		Err(anyhow::anyhow!("deliberate test failure")),
	);
}

use std::sync::mpsc;

use anyhow::Result;

use crate::Function::DeliverStartupReport;
