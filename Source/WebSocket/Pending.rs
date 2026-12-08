//! # WebSocket::Pending: the in-flight request map
//!
//! ## What this is
//!
//! Maps a request identifier to the oneshot that settles it. The reader task
//! removes an entry when a reply arrives; `invoke` removes it on send failure,
//! cancellation or deadline, so exactly one path settles each request.
//!
//! ## What it refuses
//!
//! - A double settle: every removal happens under the same lock the reader
//!   uses, and a removal that finds nothing is warned about rather than
//!   ignored.

use std::{collections::HashMap, sync::Arc};

use serde_json::Value;
use tokio::sync::{Mutex, oneshot};

pub type Type =
	Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>>;
