//! # Connection::Tests::SingleEnvelopeIsUnchanged: a single envelope is handled unchanged

use super::super::Process;
use super::EchoRegistry;

#[test]
fn Fn() {
	tokio_test::block_on(async {
		assert_eq!(
			Process::Fn(
				serde_json::json!({ "id": 7, "method": "Echo", "params": "hi" }),
				&EchoRegistry::Fn().await
			)
			.await
			.expect("single reply"),
			serde_json::json!({ "id": 7, "result": "hi" })
		);
	});
}
