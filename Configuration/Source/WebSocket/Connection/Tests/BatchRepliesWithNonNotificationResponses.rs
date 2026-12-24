//! # Connection::Tests::BatchRepliesWithNonNotificationResponses: a batch replies with its non-notification responses

use super::super::Process;
use super::EchoRegistry;

#[test]
fn Fn() {
	tokio_test::block_on(async {
		let Registry = EchoRegistry::Fn().await;

		let Response = Process::Fn(
			serde_json::json!([
				{ "id": 1, "method": "Echo", "params": "a" },

				{ "id": 2, "method": "Echo", "params": "b" },

				{ "method": "Echo", "params": "c" },
			]),
			&Registry,
		)
		.await
		.expect("batch reply");

		let Items = Response.as_array().expect("array reply");

		assert_eq!(Items.len(), 2);

		assert_eq!(Items[0], serde_json::json!({ "id": 1, "result": "a" }));

		assert_eq!(Items[1], serde_json::json!({ "id": 2, "result": "b" }));
	});
}
