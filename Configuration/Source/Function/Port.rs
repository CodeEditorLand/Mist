//! # Function::Port: the bound DNS port
//!
//! ## Contract
//!
//! - `Fn() -> u16`: the bound port, or `0` before `Start::Fn` (and always `0`
//!   without the `DNS` feature).
//!
//! ## Limits
//!
//! - Reads the process-wide [`DNSPort::Const`](super::DNSPort::Const); a second
//!   server cannot be advertised because the cell is write-once.

#[cfg(feature = "DNS")]
use super::DNSPort;

/// Returns the DNS port number.
///
/// Provides the port that the DNS server is listening on, or `0` if the
/// server has not been started yet. Without the `DNS` feature it always
/// returns `0`.
///
/// ## Returns
///
/// The port number (0-65535), or `0` if the server hasn't been started.
///
/// ## Example
///
/// ```rust
/// use Mist::Function::Port;
/// let port = Port::Fn();
/// if port > 0 {
/// 	println!("DNS server is running on port {}", port);
/// } else {
/// 	println!("DNS server has not been started");
/// }
/// ```
#[cfg(feature = "DNS")]
pub fn Fn() -> u16 { *DNSPort::Const.get().unwrap_or(&0) }

/// Returns `0`: the `DNS` feature is off, so no server can be running.
#[cfg(not(feature = "DNS"))]
pub fn Fn() -> u16 { 0 }
