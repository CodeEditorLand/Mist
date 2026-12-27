//! # Function::DeliverStartupReport: deliver the startup report to `Start::Fn`
//!
//! ## Contract
//!
//! - `Fn(<Sender>, <Report>)`: sends the bound port or error to the caller
//!   blocked in [`Start::Fn`](super::Start::Fn).
//! - Logs an undeliverable report when the receiver is gone (mechanism: `match
//!   Sender.send`).
//!
//! ## Limits
//!
//! - Only called from the detached server thread; it cannot return the failure
//!   to the caller, so it logs the payload it could not deliver.

/// Delivers a startup report to the caller blocked in [`Start::Fn`](super::Start::Fn).
///
/// The send can only fail once the receiving end is gone, which means
/// [`Start::Fn`](super::Start::Fn) has already returned or unwound. At that
/// point no caller is left to log, retry, or otherwise act on the failure, and
/// this detached thread cannot hand it back either: `thread::spawn` drops the
/// closure's return value, and the thread handle is not kept. The report is
/// therefore logged here, with the payload that could not be delivered,
/// instead of being discarded by `let _ =`.
///
/// This branch is not the normal failure path: every call below runs while
/// [`Start::Fn`](super::Start::Fn) is still blocked in `recv`, so the error
/// normally reaches it and is returned to the application. The log only covers
/// the case where the receiver vanished first.
#[cfg(feature = "DNS")]
pub(crate) fn Fn(Sender:&mpsc::Sender<Result<u16>>, Report:Result<u16>) {
	match Sender.send(Report) {
		Err(SendError) => {
			let _ = ::std::io::Write::write_fmt(
				&mut ::std::io::stderr(),
				::std::format_args!(
					"warn: [Mist] DNS start() receiver is gone; undelivered \
				 startup report: {}\n",
					match SendError.0 {
						Ok(Port) => format!("bound port {Port}"),

						Err(Error) => Error.to_string(),
					}
				),
			);
		},

		Ok(_) => {},
	}
}

use std::sync::mpsc;

use anyhow::Result;
