//! # Connection::Tests: the batch dispatch unit tests
//!
//! ## Contract
//!
//! - One test per leaf: `BatchRepliesWithNonNotificationResponses`,
//!   `NotificationOnlyBatchSendsNothing`, `EmptyBatchAnswersInvalidRequest`
//!   and `SingleEnvelopeIsUnchanged`; `EchoRegistry` is the shared in-memory
//!   registry fixture.
//!
//! ## Limits
//!
//! - Exercises `Process::Fn` and `Dispatch::Fn` in memory; no socket is
//!   opened.

mod BatchRepliesWithNonNotificationResponses;

mod EchoRegistry;

mod EmptyBatchAnswersInvalidRequest;

mod NotificationOnlyBatchSendsNothing;

mod SingleEnvelopeIsUnchanged;
