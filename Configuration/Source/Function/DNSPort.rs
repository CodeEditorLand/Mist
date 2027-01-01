//! # Function::DNSPort: the process-wide bound DNS port
//!
//! ## Contract
//!
//! - `Const: OnceCell<u16>`: the port the DNS server is running on.
//! - Set once when [`Start::Fn`](super::Start::Fn) is called and remains
//!   constant thereafter; read by [`Port::Fn`](super::Port::Fn).
//! - `MUST NOT` be written more than once: a second `set` returns `Err`
//!   (mechanism: `OnceCell::set`).
//!
//! ## Limits
//!
//! - Only compiled with the `DNS` feature; without it `Port::Fn` returns `0`.
//!
//! # Example
//!
//! ```rust
//! use Mist::Function::DNSPort;
//! let _cell = &DNSPort::Const;
//! ```

/// Global DNS port number.
///
/// Stores the port number that the DNS server is running on.
/// Set once when [`Start::Fn`](super::Start::Fn) is called and remains constant
/// thereafter. Only compiled with the `DNS` feature.
#[cfg(feature = "DNS")]
pub static Const: OnceCell<u16> = OnceCell::new();

use once_cell::sync::OnceCell;
