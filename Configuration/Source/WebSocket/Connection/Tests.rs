//! # Connection::Tests: the batch dispatch unit tests
//!
//! ## Contract
//!
//! - One test per leaf: `BatchRepliesWithNonNotificationResponses`,
//!   `NotificationOnlyBatchSendsNothing`, `EmptyBatchAnswersInvalidRequest` and
//!   `SingleEnvelopeIsUnchanged`; `EchoRegistry` is the shared in-memory
//!   registry fixture.
//!
//! ## Limits
//!
//! - Exercises `Process::Fn` and `Dispatch::Fn` in memory; no socket is opened.

#[path = "Tests/BatchRepliesWithNonNotificationResponses.rs"]
mod BatchRepliesWithNonNotificationResponses;

#[path = "Tests/EchoRegistry.rs"]
mod EchoRegistry;

#[path = "Tests/EmptyBatchAnswersInvalidRequest.rs"]
mod EmptyBatchAnswersInvalidRequest;

#[path = "Tests/NotificationOnlyBatchSendsNothing.rs"]
mod NotificationOnlyBatchSendsNothing;

#[path = "Tests/SingleEnvelopeIsUnchanged.rs"]
mod SingleEnvelopeIsUnchanged;
