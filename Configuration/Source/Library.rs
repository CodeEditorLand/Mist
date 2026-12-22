//! # Mist::Library: private DNS for local-first networking
//!
//! ## Contract
//!
//! - Crate root: declares `Template` (`#[macro_use]`), `Assembly` and
//!   `Boundary` always; the `DNS` feature adds `Server`, `Zone`, `Resolver`,
//!   `ForwardSecurity`, `DNSPort`, `start` and the `#[cfg(test)]` module
//!   `Test`; the `WebSocket` feature adds the `WebSocket` transport.
//! - `start(<PreferredPort>) -> Result<u16>`: refuses unless `Enabled` holds
//!   (`MistDNS=Enabled` in the runtime environment), then binds UDP on
//!   `127.0.0.1:<PreferredPort>` (falls back to an OS-assigned ephemeral port),
//!   binds TCP on the same port, builds the catalog through
//!   `Server::Build::Fn`, spawns the server on a detached thread, sets
//!   `DNSPort` and returns the bound port.
//! - `Port() -> u16`: the bound port, or `0` before `start` (and always `0`
//!   without the `DNS` feature).
//! - `Enabled() -> bool`: reads `MistDNS` (runtime env first, then the
//!   compile-time value) and accepts `Enabled`, `1`, `true` or `On`.
//! - `MUST NOT` start twice: a second `start` returns `Err` (mechanism: `match
//!   DNSPort.get()` + `Result`).
//! - `MUST` report success only after both sockets are registered: `start`
//!   blocks on `Receiver::recv` and returns `Err` on bind failure, port `0`, a
//!   build failure, or a sender dropped before reporting (mechanism: `mpsc`
//!   channel + `Result`).
//! - `DeliverStartupReport` logs an undeliverable report when the `start`
//!   receiver is gone (mechanism: `match Sender.send`).
//!
//! ## Limits
//!
//! - Without the `DNS` feature no DNS server, hickory dependency or zone
//!   handler is compiled; the feature is off by default and meant for tests
//!   and opt-in dev runs.
//! - `DNSPort` is process-wide and write-once; the detached server has no
//!   shutdown handle and ends only with the process.
//! - The preferred port is a request, not a guarantee: the OS may assign
//!   another port, and the returned value is the bound one.
//!
//! Because: the server runs on a detached thread that reports the real bound
//! port over a channel, so `start` can never advertise success for an unbound
//! socket.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[cfg(feature = "DNS")]
use anyhow::Result;
#[cfg(feature = "DNS")]
use hickory_server::Server as Hickory;
#[cfg(feature = "DNS")]
use once_cell::sync::OnceCell;
#[cfg(feature = "DNS")]
use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr},
	sync::mpsc,
	thread,
};
#[cfg(feature = "DNS")]
use tokio::net::{TcpListener as Listener, UdpSocket as Socket};

// Public module exports (PascalCase per project convention)
#[macro_use]
pub mod Template;

pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

#[cfg(feature = "DNS")]
pub mod Server;

#[cfg(feature = "DNS")]
pub mod Zone;

#[cfg(feature = "DNS")]
pub mod Resolver;

#[cfg(feature = "DNS")]
pub mod ForwardSecurity;

// WebSocket transport for the Sky↔Cocoon extension-API path
#[cfg(feature = "WebSocket")]
pub mod WebSocket;

#[cfg(all(test, feature = "DNS"))]
mod Test;

/// Global DNS port number.
///
/// Stores the port number that the DNS server is running on.
/// Set once when [`start`] is called and remains constant thereafter.
/// Only compiled with the `DNS` feature.
///
/// # Example
///
/// ```rust
/// use Mist::Port;
/// let port = Port();
/// ```
#[cfg(feature = "DNS")]
pub static DNSPort:OnceCell<u16> = OnceCell::new();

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
/// use Mist::Port;
/// let port = Port();
/// if port > 0 {
/// 	println!("DNS server is running on port {}", port);
/// } else {
/// 	println!("DNS server has not been started");
/// }
/// ```
#[cfg(feature = "DNS")]
pub fn Port() -> u16 { *DNSPort.get().unwrap_or(&0) }

/// Returns `0`: the `DNS` feature is off, so no server can be running.
#[cfg(not(feature = "DNS"))]
pub fn Port() -> u16 { 0 }

/// Parses a `MistDNS` setting (`Enabled`, `1`, `true` or `On`).
///
/// # Example
///
/// ```rust
/// use Mist::Enabled_Value;
/// assert!(Enabled_Value("Enabled"));
/// assert!(!Enabled_Value("Disabled"));
/// ```
#[cfg(feature = "DNS")]
pub fn Enabled_Value(Value:&str) -> bool {
	matches!(
		Value.trim(),
		"Enabled" | "enabled" | "1" | "true" | "On" | "on"
	)
}

/// Returns whether the DNS server is enabled in the environment.
///
/// Reads `MistDNS` from the runtime environment first, then the compile-time
/// value, and treats only `Enabled`, `1`, `true` or `On` as enabled.
#[cfg(feature = "DNS")]
pub fn Enabled() -> bool {
	let Setting = std::env::var("MistDNS")
		.ok()
		.or_else(|| option_env!("MistDNS").map(|Value| Value.to_string()))
		.unwrap_or_else(|| String::from("Disabled"));

	Enabled_Value(&Setting)
}

/// Delivers a startup report to the caller blocked in [`start`].
///
/// The send can only fail once the receiving end is gone, which means
/// [`start`] has already returned or unwound. At that point no caller is left
/// to log, retry, or otherwise act on the failure, and this detached thread
/// cannot hand it back either: `thread::spawn` drops the closure's return
/// value, and the thread handle is not kept. The report is therefore logged
/// here, with the payload that could not be delivered, instead of being
/// discarded by `let _ =`.
///
/// This branch is not the normal failure path: every call below runs while
/// [`start`] is still blocked in `recv`, so the error normally reaches it and
/// is returned to the application. The log only covers the case where the
/// receiver vanished first.
#[cfg(feature = "DNS")]
fn DeliverStartupReport(Sender:&mpsc::Sender<Result<u16>>, Report:Result<u16>) {
	match Sender.send(Report) {
		Err(SendError) => {
			eprintln!(
				"warn: [Mist] DNS start() receiver is gone; undelivered \
				 startup report: {}",
				match SendError.0 {
					Ok(Port) => format!("bound port {Port}"),

					Err(Error) => Error.to_string(),
				}
			);
		},

		Ok(_) => {},
	}
}

/// Starts the DNS server for the CodeEditorLand private network.
///
/// Performs the following steps:
/// 1. Binds the DNS sockets to `127.0.0.1:{preferred_port}`, or to an
///    OS-assigned ephemeral port when that address is unavailable or
///    `preferred_port` is `0`
/// 2. Builds the DNS catalog with the `editor.land` zone
/// 3. Spawns the DNS server as a background task and waits for it to report the
///    port it actually bound
/// 4. Sets the `DNSPort` global variable to that real port
/// 5. Returns the real bound port
///
/// The DNS server runs in the background and can be stopped by dropping
/// the application.
///
/// ## Parameters
///
/// * `preferred_port` - The preferred port number to use. If this port is
///   already in use, the server falls back to an OS-assigned ephemeral port.
///
/// ## Returns
///
/// `Ok(port)` with the port number the server is listening on,
/// or an error if the server failed to start.
///
/// ## Errors
///
/// Returns `Err` when `MistDNS` does not enable the server (`Enabled`), when
/// the server was already started, when the Tokio runtime or the DNS catalog
/// cannot be built, when the UDP or TCP socket cannot be bound, when the bound
/// port is `0`, or when the detached server task ends before reporting a bound
/// port.
///
/// ## Example
///
/// ```rust,no_run
/// use Mist::start;
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
/// 	// Start DNS server, preferring port 5353
/// 	let port = start(5353)?;
/// 	println!("DNS server started on port {}", port);
/// 	tokio::signal::ctrl_c().await?;
/// 	Ok(())
/// }
/// ```
#[cfg(feature = "DNS")]
pub fn start(preferred_port:u16) -> Result<u16> {
	if !Enabled() {
		return Err(anyhow::anyhow!(
			"Mist DNS is disabled; set MistDNS=Enabled to start the server"
		));
	}

	// A second bind would leave two servers fighting over the one global
	// port. Refuse early so the caller can fall back instead of getting a
	// port that no server actually owns.
	match DNSPort.get() {
		Some(_) => {
			eprintln!(
				"warn: [Mist] DNS server already started; refusing a second \
				 start()"
			);

			return Err(anyhow::anyhow!("DNS server already started"));
		},

		None => {},
	}

	// The detached server reports the port it actually bound over this
	// channel. `start` blocks on the receive, so it can never advertise
	// success before the sockets are live, and a panic in the detached task
	// drops the sender, which we surface as an error instead of a false
	// success on an unbound server.
	let (Sender, Receiver) = mpsc::channel::<Result<u16>>();

	thread::spawn(move || {
		let Runtime =
			M!(Take_Ok(tokio::runtime::Runtime::new(), Built, Error, {
				eprintln!(
					"warn: [Mist] failed to build DNS runtime: {}",
					Error
				);

				DeliverStartupReport(
					&Sender,
					Err(anyhow::anyhow!(
						"failed to build DNS runtime: {}",
						Error
					)),
				);

				return;
			}));

		Runtime.block_on(async move {
			let Loopback = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));

			// Bind once and keep the socket: this is the authoritative bind.
			let UDPSocket =
				match Socket::bind(SocketAddr::new(Loopback, preferred_port))
					.await
				{
					Ok(Bound) => Bound,

					Err(Error) => {
						// A requested port already taken by another process is
						// a normal non-happy path: warn and let the OS pick a
						// free ephemeral port instead of failing the whole
						// host.
						eprintln!(
							"warn: [Mist] preferred DNS port {} unavailable \
							 ({}); selecting an ephemeral port",
							preferred_port, Error
						);

						M!(Take_Ok(
							Socket::bind(SocketAddr::new(Loopback, 0)).await,
							Bound,
							Error,
							{
								eprintln!(
									"warn: [Mist] failed to bind DNS UDP \
									 socket: {}",
									Error
								);

								DeliverStartupReport(
									&Sender,
									Err(anyhow::anyhow!(
										"failed to bind DNS UDP socket: {}",
										Error
									)),
								);

								return;
							}
						))
					},
				};

			let Port = match UDPSocket.local_addr() {
				Ok(Address) => Address.port(),

				Err(Error) => {
					eprintln!(
						"warn: [Mist] failed to read bound DNS UDP port: {}",
						Error
					);

					DeliverStartupReport(
						&Sender,
						Err(anyhow::anyhow!(
							"failed to read bound DNS UDP port: {}",
							Error
						)),
					);

					return;
				},
			};

			// A zero means the socket did not really bind; never report it as
			// a successful start.
			match Port {
				0 => {
					eprintln!(
						"warn: [Mist] DNS socket reported port 0 after bind; \
						 refusing to advertise success"
					);

					DeliverStartupReport(
						&Sender,
						Err(anyhow::anyhow!("DNS socket bound to port 0")),
					);

					return;
				},

				_ => {},
			}

			let Address = SocketAddr::new(Loopback, Port);

			// UDP and TCP use separate protocol namespaces, so the same
			// numeric port is valid for both, exactly as in Server::Serve.
			let TCPListener =
				M!(Take_Ok(Listener::bind(Address).await, Bound, Error, {
					eprintln!(
						"warn: [Mist] failed to bind DNS TCP listener on {}: \
						 {}",
						Address, Error
					);

					DeliverStartupReport(
						&Sender,
						Err(anyhow::anyhow!(
							"failed to bind DNS TCP listener on {}: {}",
							Address,
							Error
						)),
					);

					return;
				}));

			let mut Service =
				Hickory::new(M!(Take_Ok(Server::Build::Fn(), Built, Error, {
					eprintln!(
						"warn: [Mist] failed to build DNS catalog: {}",
						Error
					);

					DeliverStartupReport(&Sender, Err(Error));

					return;
				})));

			Service.register_socket(UDPSocket);

			Service.register_listener(
				TCPListener,
				std::time::Duration::from_secs(5),
				65_535,
			);

			// Report the real bound port only now, after both sockets are
			// registered and the server is ready to run.
			match Sender.send(Ok(Port)) {
				Err(_) => {
					eprintln!(
						"warn: [Mist] DNS start() receiver dropped before the \
						 bound port was delivered"
					)
				},

				Ok(_) => {},
			}

			match Service.block_until_done().await {
				Err(Error) => {
					eprintln!("warn: [Mist] DNS server stopped: {:?}", Error)
				},

				Ok(_) => {},
			}
		});
	});

	// Block until the detached server has bound and reported its real port.
	// A closed channel means the task panicked before binding: never claim
	// success on an unbound server, and never let the panic reach the caller.
	match Receiver.recv() {
		Ok(Ok(BoundPort)) => {
			match DNSPort.set(BoundPort) {
				Ok(_) => Ok(BoundPort),

				Err(_) => Err(anyhow::anyhow!("DNS port has already been set")),
			}
		},

		Ok(Err(Error)) => {
			eprintln!("warn: [Mist] DNS server failed to bind: {}", Error);

			Err(Error)
		},

		Err(Error) => {
			eprintln!(
				"warn: [Mist] DNS server task ended before binding ({}); \
				 reporting failure",
				Error
			);

			Err(anyhow::anyhow!(
				"DNS server task ended before binding: {}",
				Error
			))
		},
	}
}
