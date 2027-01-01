//! # Function::Start: start the loopback DNS server
//!
//! ## Contract
//!
//! - `Fn(<PreferredPort>) -> Result<u16>`: refuses unless `Enabled::Fn` holds,
//!   binds UDP on `127.0.0.1:<PreferredPort>` (ephemeral fallback), binds TCP
//!   on the same port, builds the catalog through `Server::Build::Fn`, spawns
//!   the server through `Hosted::Execution::Spawn::Thread` (named
//!   `mist-dns-server`) running a bounded `Hosted::Execution::Runtime::Build`
//!   (Maintain Tokio topology) driven by `Runtime::Block_On_Owned`, sets
//!   `DNSPort::Const` and returns the bound port.
//! - `MUST NOT` start twice: a second call, including one racing the first,
//!   returns `Err` (mechanism: `StartLock` serialises the check-and-start, then
//!   `DNSPort::Const.get()` + `Result`).
//! - `MUST` report success only after both sockets are registered: blocks on
//!   `Receiver.recv` and returns `Err` on bind failure, port `0`, a build
//!   failure, or a dropped sender (mechanism: `mpsc` + `Result`).
//!
//! ## Limits
//!
//! - The detached server has no shutdown handle and ends only with the process;
//!   the preferred port is a request, not a guarantee.

/// Serialises start attempts so two racing callers cannot both pass the
/// already-started check and spawn two servers.
static StartLock:std::sync::Mutex<()> = std::sync::Mutex::new(());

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
/// Returns `Err` when `MistDNS` does not enable the server (`Enabled::Fn`),
/// when the server was already started, when the Tokio runtime or the DNS
/// catalog cannot be built, when the UDP or TCP socket cannot be bound, when
/// the bound port is `0`, or when the detached server task ends before
/// reporting a bound port.
///
/// ## Example
///
/// ```rust,no_run
/// use Mist::Function::Start;
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
/// 	// Start DNS server, preferring port 5353
/// 	let port = Start::Fn(5353)?;
/// 	println!("DNS server started on port {}", port);
/// 	tokio::signal::ctrl_c().await?;
/// 	Ok(())
/// }
/// ```
#[cfg(feature = "DNS")]
pub fn Fn(preferred_port:u16) -> Result<u16> {

	let _StartGuard = M!(Locked(StartLock));

	if !Enabled::Fn() {
		return Err(anyhow::anyhow!(
			"Mist DNS is disabled; set MistDNS=Enabled to start the server"
		));
	}

	// A second bind would leave two servers fighting over the one global
	// port. Refuse early so the caller can fall back instead of getting a
	// port that no server actually owns.
	match DNSPort::Const.get() {
		Some(_) => {
			Hosted::Stdio::Warn::Fn(format_args!(
				"warn: [Mist] DNS server already started; refusing a second \
				 start()"
			));

			return Err(anyhow::anyhow!("DNS server already started"));
		},

		None => {},
	}

	// The detached server reports the port it actually bound over this
	// channel. `Start::Fn` blocks on the receive, so it can never advertise
	// success before the sockets are live, and a panic in the detached task
	// drops the sender, which we surface as an error instead of a false
	// success on an unbound server.
	let (Sender, Receiver) = mpsc::channel::<Result<u16>>();

	let _ = Hosted::Execution::Spawn::Thread("mist-dns-server", 0, move || {
		let Runtime =
			M!(Take_Ok(Hosted::Execution::Runtime::Build(Hosted::Execution::Topology::Topology::Maintain().Tokio), Built, Error, {
				Hosted::Stdio::Warn::Fn(format_args!(
					"warn: [Mist] failed to build DNS runtime: {}",

					Error
				));

				DeliverStartupReport::Fn(
					&Sender,

					Err(anyhow::anyhow!(
						"failed to build DNS runtime: {}",

						Error
					)),
				);

				return;
			}));

		Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async move {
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
						Hosted::Stdio::Warn::Fn(format_args!(
							"warn: [Mist] preferred DNS port {} unavailable \
							 ({}); selecting an ephemeral port",
							preferred_port, Error
						));

						M!(Take_Ok(
							Socket::bind(SocketAddr::new(Loopback, 0)).await,

							Bound,

							Error,

							{
								Hosted::Stdio::Warn::Fn(format_args!(
									"warn: [Mist] failed to bind DNS UDP \
									 socket: {}",
									Error
								));

								DeliverStartupReport::Fn(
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
					Hosted::Stdio::Warn::Fn(format_args!(
						"warn: [Mist] failed to read bound DNS UDP port: {}",

						Error
					));

					DeliverStartupReport::Fn(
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
					Hosted::Stdio::Warn::Fn(format_args!(
						"warn: [Mist] DNS socket reported port 0 after bind; \
						 refusing to advertise success"
					));

					DeliverStartupReport::Fn(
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
					Hosted::Stdio::Warn::Fn(format_args!(
						"warn: [Mist] failed to bind DNS TCP listener on {}: \
						 {}",
						Address, Error
					));

					DeliverStartupReport::Fn(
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
					Hosted::Stdio::Warn::Fn(format_args!(
						"warn: [Mist] failed to build DNS catalog: {}",

						Error
					));

					DeliverStartupReport::Fn(&Sender, Err(Error));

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
					Hosted::Stdio::Warn::Fn(format_args!(
						"warn: [Mist] DNS start() receiver dropped before the \
						 bound port was delivered"
					))
				},

				Ok(_) => {},
			}

			match Service.block_until_done().await {
				Err(Error) => {
					Hosted::Stdio::Warn::Fn(format_args!(
						"warn: [Mist] DNS server stopped: {:?}",

						Error
					))
				},

				Ok(_) => {},
			}
		});
	})
	.expect("Mist DNS server thread");

	// Block until the detached server has bound and reported its real port.
	// A closed channel means the task panicked before binding: never claim
	// success on an unbound server, and never let the panic reach the caller.
	match Receiver.recv() {
		Ok(Ok(BoundPort)) => {
			match DNSPort::Const.set(BoundPort) {
				Ok(_) => Ok(BoundPort),

				Err(_) => Err(anyhow::anyhow!("DNS port has already been set")),
			}
		},

		Ok(Err(Error)) => {
			Hosted::Stdio::Warn::Fn(format_args!(
				"warn: [Mist] DNS server failed to bind: {}",

				Error
			));

			Err(Error)
		},

		Err(Error) => {
			Hosted::Stdio::Warn::Fn(format_args!(
				"warn: [Mist] DNS server task ended before binding ({}); \
				 reporting failure",
				Error
			));

			Err(anyhow::anyhow!(
				"DNS server task ended before binding: {}",

				Error
			))
		},
	}
}

use std::{
	net::{IpAddr, Ipv4Addr, SocketAddr},
	sync::mpsc,
};

use anyhow::Result;

use hickory_server::Server as Hickory;

use tokio::net::{TcpListener as Listener, UdpSocket as Socket};

use super::{DNSPort, DeliverStartupReport, Enabled};

use crate::Server;
