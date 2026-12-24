//! # Connection::Tests::EmptyBatchAnswersInvalidRequest: an empty batch answers one Invalid Request

#[test]
fn Fn() {
	tokio_test::block_on(async {
		let Registry = EchoRegistry::Fn().await;

		let Response = Process::Fn(serde_json::json!([]), &Registry)
			.await
			.expect("invalid request reply");

		assert_eq!(Response["id"], Value::Null);

		assert_eq!(Response["error"]["code"], -32600);

		assert_eq!(Response["error"]["message"], "Invalid Request");
	});
}

use serde_json::Value;

use super::super::Process;
use super::EchoRegistry;
