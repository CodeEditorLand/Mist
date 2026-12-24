//! # Connection::Tests::NotificationOnlyBatchSendsNothing: an all-notification batch sends nothing

use super::super::Process;
use super::EchoRegistry;

#[test]
fn Fn() {
	tokio_test::block_on(async {
		assert!(
			Process::Fn(
				serde_json::json!([
					{ "method": "Echo", "params": "a" },

					{ "method": "Echo", "params": "b" },
				]),
				&EchoRegistry::Fn().await
			)
			.await
			.is_none()
		);
	});
}
