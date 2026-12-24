# **Mist**

**Plane / Owner** - Product plane, owner `Mist`: consumes observed/classified
`RouteState` rows and generated contracts; never reads `Research/Keys`, driver
crates or `Research/` artifacts; boundary audited by `Maintain::Boundary`
(`MaintainBoundary` / `ElementBoundary` gates).

<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/Mist" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Mist?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Mist?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Mist?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Mist" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Mist?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Mist?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Mist?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Mist" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Mist?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Mist?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Mist?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Mist" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Mist/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Mist/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Mist/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

DNS Isolation for the `editor.land` Private Network 🌫️

> **Development environments that communicate over the public internet expose
> services to unnecessary risk. DNS resolution for local services goes through
> external resolvers, leaking information about the development setup.**

_"Nothing leaks to the public internet. A clean network boundary between the
editor and the outside world."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Mist/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Mist.svg)](https://crates.io/crates/Mist)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85.0+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

**[Rust API Documentation](https://rust.documentation.mist.editor.land/)** 📖

---

## Overview 📋

**Mist** provides DNS isolation and private network resolution for the
**Land** 🏞️ Code Editor. It runs a local authoritative DNS server for the
`editor.land` zone. The served `editor.land` names resolve to loopback
(`127.0.0.0/24`), and every name outside the zone is refused. No query ever
leaves the machine.

For the editor, **Mist** gives its own components private names that stay on the
machine. `editor.land` lookups resolve to loopback, and nothing is forwarded to
public resolvers.

Editor components need to discover each other on the private network, but
standard DNS resolution leaks queries to external resolvers. **Mist** solves
this by answering `editor.land` itself. There is no allowlist and no forwarder,
so there is nothing to leak.

The local `WebSocket` channel also gives the UI and the extension host a direct
path. Extension calls avoid the extra hops of the older route.

Both servers bind to loopback only. Every `WebSocket` upgrade must present the
per-spawn shared secret.

The DNS server is opt-in and test-focused. The `DNS` Cargo feature is off by
default and compiles the Hickory-backed server, zone and resolvers. Starting the
server also requires `MistDNS=Enabled` in the runtime environment. Without the
feature, `Mist::Function::Port::Fn()` returns `0` and no hickory dependency is
built.

The `WebSocket` feature is also off by default. It compiles the `JSON`-RPC
transport. Without either feature, only `Template`, `Assembly`, `Boundary` and
`Function` (`Port::Fn`) are built.

**Mist** also carries the direct **Sky** 🌌 ↔ **Cocoon** 🦋 path. It is a
local-first `JSON`-RPC `WebSocket` transport with a per-spawn shared secret. It
removes the Tauri-invoke + `gRPC` double hop for high-frequency extension-API
traffic.

**Mist is engineered to:**

1. **Serve the zone authoritatively.** Hold one zone handler for `editor.land.`
   built from its SOA, NS and A records, so in-zone queries get authoritative
   answers.
2. **Refuse everything else.** No allowlist and no forwarder: any name outside
   `editor.land.` has no zone handler and is answered `REFUSED`.
3. **Bridge Sky and Cocoon directly.** Run a local `JSON`-RPC `WebSocket`
   transport with shared-secret authentication on every upgrade request.
4. **Resolve locally for consumers.** Short-circuit `*.editor.land` to
   `127.0.0.1` for a `reqwest` DNS override and keep the DNS server bound to
   loopback only.

---

## Key Features 🌫️

- **Authoritative zone.**

    The server holds the records for `editor.land` and answers in-zone queries
    itself. It builds the SOA, NS and A records and loads them into one
    in-memory zone handler. A custom-origin handler is also available, and it
    refuses a record set with no SOA.

- **Explicit refusal.**

    Nothing is forwarded. The server holds exactly one zone handler for
    `editor.land`, so every name outside the zone is answered `REFUSED`. There
    is no allowlist and no forwarder.

- **Loopback binding.**

    The DNS server binds UDP and TCP to `127.0.0.1` only. No external host can
    query it.

- **Dynamic port allocation.**

    The server prefers the port it is given on `127.0.0.1` and falls back to an
    OS-assigned port. It reports the port it actually bound, so callers never
    advertise an unbound server.

- **Async server.**

    The Hickory DNS server runs asynchronously over the loopback UDP and TCP
    listeners.

- **WebSocket transport.**

    A local `JSON`-RPC channel connects **Sky** 🌌 and **Cocoon** 🦋 directly.
    Every spawn gets a random 32-byte shared secret. Clients present it as an
    `X-Land-Secret` header, a `?secret=<hex>` query parameter, or a
    `Sec-WebSocket-Protocol` entry. Browsers use the subprotocol entry because
    they cannot set custom upgrade headers. Connections without it are rejected
    with `403 Forbidden` before any message is read.

- **Typed invoke surface.**

    The channel dispatches methods through a typed registry with per-method
    handlers and a catch-all fallback. Each request has a deadline, and failures
    return typed errors. Secret checks are constant-time.

- **DNS resolver.**

    A resolver answers `*.editor.land` with `127.0.0.1` for a `reqwest` DNS
    override. Other names fall through to the system resolver. Another resolver
    queries the local DNS server over UDP for in-zone names.

---

## Core Architecture Principles 🏗️

| Principle                   | Description                                                                                                                                                    | Key Components                                   |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| **Network Isolation**       | All `editor.land` resolution stays local. The server binds to `127.0.0.1` only, the zone resolves to `127.0.0.0/24`, and nothing is forwarded.                 | `Server`, `Zone`, `ForwardSecurity`              |
| **Explicit Refusal**        | Any name outside `editor.land.` has no zone handler and is answered `REFUSED`; there is no allowlist and no forwarder to fall back on.                         | `ForwardSecurity`, `Server::Build`               |
| **Authenticated Transport** | The `WebSocket` `JSON`-RPC channel requires a per-spawn shared secret on every upgrade request; connections without it are refused before any message is read. | `WebSocket`, `Authorize`, `Secret`, `Credential` |
| **Minimal Surface**         | A flat module structure with no unnecessary abstractions. Each module has a single, well-defined responsibility with a clear public API.                       | `Library`, `Server`, `Zone`, `Resolver`          |
| **Composability**           | An independent resolver for other Land components: a consumer creates a resolver pointed at the local DNS server without additional configuration.             | `Resolver::Loopback`, `Resolver::Land`           |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef mist     fill:#e0f0ff,stroke:#2471a3,stroke-width:2px,color:#001030;
    classDef zone     fill:#d4f5d4,stroke:#27ae60,stroke-width:1px,color:#0a3a0a;
    classDef refuse   fill:#fff3c0,stroke:#f39c12,stroke-width:1px,color:#5a3e00;
    classDef consumer fill:#f0d0ff,stroke:#9b59b6,stroke-width:1px,color:#2c0050;
    classDef external fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;

    subgraph CONSUMERS["Land Components - DNS + WebSocket Clients"]
        Mountain["Mountain ⛰️\nstarts Mist, reads DNSPort"]:::consumer
        Cocoon["Cocoon 🦋\nNode.js sidecar (DNS override + WebSocket peer)"]:::consumer
        Air["Air 🪁\nHTTP client with Loopback resolver"]:::consumer
        Sky["Sky 🌌\nbrowser workbench (WebSocket peer)"]:::consumer
    end

    subgraph MIST["Mist 🌫️ - Local DNS + WebSocket Server (127.0.0.1:PORT)"]
        direction TB
        Server["Server - Hickory DNS\nUDP + TCP listeners on loopback"]:::mist
        Zone["Zone - Authoritative Zone\nSOA/NS/A for editor.land"]:::zone
        Refuse["ForwardSecurity - no forwarder\nout-of-zone → REFUSED"]:::refuse
    Resolver["Resolver - Loopback DNS client\nLand/Tokio"]:::mist
        WSTransport["WebSocket - Sky↔Cocoon JSON-RPC\nshared-secret auth"]:::mist

        Server --> Zone
        Server --> Refuse
        Server --> Resolver
    end

    Other["Any name outside editor.land."]:::external

    Mountain -- spawns + DNSPort --> Server
    Cocoon -- DNS queries --> Server
    Air -- DNS queries --> Resolver
    Cocoon <--> WSTransport
    Sky <--> WSTransport
    Other -- no zone handler --> Refuse
```

**Connection paths:**

| Path                  | Protocol                         | Use Case                                                    |
| --------------------- | -------------------------------- | ----------------------------------------------------------- |
| Mountain ⛰️ → Mist 🌫️ | Process spawn + port handoff     | Application initialization, reads `DNSPort` managed state   |
| Cocoon 🦋 → Mist 🌫️   | DNS over UDP/TCP to `127.0.0.1`  | `Node.js` sidecar DNS resolution for `editor.land` domains  |
| Air 🪁 → Mist 🌫️      | `Resolver::Loopback` (`reqwest`) | HTTP client DNS configured to use the local resolver        |
| Cocoon 🦋 ↔ Mist 🌫️   | `JSON`-RPC over `WebSocket`      | Direct Sky↔Cocoon extension-API traffic, shared-secret auth |
| Sky 🌌 ↔ Mist 🌫️      | `JSON`-RPC over `WebSocket`      | Browser workbench side of the same direct transport         |
| Mist 🌫️ → out-of-zone | DNS `REFUSED`                    | No allowlist, no forwarder: nothing is resolved externally  |

---

## Key Components 🧩

| Component            | Path                                           | Description                                                                                |
| -------------------- | ---------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Library Entry        | `Configuration/Source/Library.rs`              | Module index; the crate-root API lives in `Function` (`Function::Start::Fn`, `Function::Port::Fn`, `Function::DNSPort::Const`). |
| Assembly             | `Configuration/Source/Assembly.rs`             | The Mist Element's `Composite` assembly declaration.                                       |
| Template             | `Configuration/Source/Template.rs`             | Mist's local lexemes.                                                                      |
| DNS Server           | `Configuration/Source/Server.rs`               | The loopback DNS server: async hickory server over the one zone handler (`DNS` feature).   |
| Server Build         | `Configuration/Source/Server/Build.rs`         | The catalog: one zone handler for `editor.land.`, nothing else.                            |
| Server Serve         | `Configuration/Source/Server/Serve.rs`         | Bind UDP/TCP to loopback and serve.                                                        |
| Zone                 | `Configuration/Source/Zone.rs`                 | The authoritative `editor.land` zone.                                                      |
| Zone Authority       | `Configuration/Source/Zone/Authority.rs`       | The `editor.land` handler loaded from the zone records.                                    |
| Zone Custom          | `Configuration/Source/Zone/Custom.rs`          | A handler for an arbitrary origin; refuses a record set with no SOA.                       |
| Zone Handler         | `Configuration/Source/Zone/Handler.rs`         | Load records into a zone handler; the serial is read from the SOA.                         |
| Zone Record          | `Configuration/Source/Zone/Record.rs`          | Builds the SOA, NS and A records for `editor.land.`.                                       |
| Forward Security     | `Configuration/Source/ForwardSecurity.rs`      | The DNS forward boundary: no allowlist and no forwarder; out-of-zone names are refused.    |
| DNS Resolver         | `Configuration/Source/Resolver.rs`             | DNS resolution for the private network (`Land`, `Loopback`, `Tokio`).                      |
| Resolver Loopback    | `Configuration/Source/Resolver/Loopback.rs`    | The in-zone short-circuit: `Struct::New` resolves `*.editor.land` to `127.0.0.1`.          |
| Resolver Land        | `Configuration/Source/Resolver/Land.rs`        | `Fn` builds the in-zone resolver that queries Mist's own DNS server on `127.0.0.1:<Port>`. |
| Resolver Tokio       | `Configuration/Source/Resolver/Tokio.rs`       | Loopback DNS client resolver for `reqwest`; A-record UDP queries to `127.0.0.1:<Port>`.    |
| WebSocket            | `Configuration/Source/WebSocket.rs`            | `JSON`-RPC over `WebSocket` for the direct Sky↔Cocoon path.                                |
| WebSocket Authorize  | `Configuration/Source/WebSocket/Authorize.rs`  | The upgrade gate: header, query parameter or subprotocol; otherwise `403 Forbidden`.       |
| WebSocket Client     | `Configuration/Source/WebSocket/Client.rs`     | The client side of the bridge; sends the `X-Land-Secret` upgrade header.                   |
| WebSocket Connection | `Configuration/Source/WebSocket/Connection.rs` | One accepted connection.                                                                   |
| WebSocket Credential | `Configuration/Source/WebSocket/Credential.rs` | Constant-time credential check.                                                            |
| WebSocket Error      | `Configuration/Source/WebSocket/Error.rs`      | Typed invoke failures.                                                                     |
| WebSocket Fallback   | `Configuration/Source/WebSocket/Fallback.rs`   | The catch-all handler.                                                                     |
| WebSocket Handler    | `Configuration/Source/WebSocket/Handler.rs`    | The per-method handler.                                                                    |
| WebSocket Pending    | `Configuration/Source/WebSocket/Pending.rs`    | The in-flight request map.                                                                 |
| WebSocket Registry   | `Configuration/Source/WebSocket/Registry.rs`   | The method dispatch table.                                                                 |
| WebSocket Secret     | `Configuration/Source/WebSocket/Secret.rs`     | The per-spawn shared secret (32 random bytes, hex-encoded).                                |
| WebSocket Serve      | `Configuration/Source/WebSocket/Serve.rs`      | The loopback listener.                                                                     |
| WebSocket Timeout    | `Configuration/Source/WebSocket/Timeout.rs`    | The per-request deadline.                                                                  |
| Test                 | `Configuration/Source/Test.rs`                 | The DNS startup tests.                                                                     |

---

## Project Structure 🗺️

```text
Mist/
├── Configuration/
│   └── Source/                     # Crate root (lib)
│       ├── Library.rs              # Module index, start, Port, DNSPort
│       ├── Assembly.rs             # Mist's Composite assembly
│       ├── Template.rs             # Mist's local lexemes
│       ├── Test.rs                 # DNS startup tests
│       ├── ForwardSecurity.rs      # The forward boundary - nothing forwarded
│       ├── Server.rs               # Loopback DNS server
│       ├── Server/
│       │   ├── Build.rs            # The catalog: one zone handler
│       │   └── Serve.rs            # Bind and serve
│       ├── Zone.rs                 # Authoritative editor.land zone
│       ├── Zone/
│       │   ├── Authority.rs        # The editor.land handler
│       │   ├── Custom.rs           # Arbitrary origin handler
│       │   ├── Handler.rs          # Load records, read the SOA serial
│       │   └── Record.rs           # SOA/NS/A records
│       ├── Resolver.rs             # DNS resolution for the private network
│       ├── Resolver/
│       │   ├── Land.rs             # Loopback resolver builder
│       │   ├── Loopback.rs         # In-zone short-circuit
│       │   └── Tokio.rs            # Loopback DNS client resolver
│       ├── WebSocket.rs            # JSON-RPC over WebSocket
│       └── WebSocket/
│           ├── Authorize.rs        # The upgrade gate
│           ├── Client.rs           # The client side of the bridge
│           ├── Connection.rs       # One accepted connection
│           ├── Credential.rs       # Constant-time credential check
│           ├── Error.rs            # Typed invoke failures
│           ├── Fallback.rs         # The catch-all handler
│           ├── Handler.rs          # The per-method handler
│           ├── Pending.rs          # The in-flight request map
│           ├── Registry.rs         # The method dispatch table
│           ├── Secret.rs           # The per-spawn shared secret
│           ├── Serve.rs            # The loopback listener
│           └── Timeout.rs          # The per-request deadline
├── Source/
│   └── Template.rs                 # The template source
├── Test/
│   ├── Integration.rs              # Integration test suite
│   └── Assembly.rs                 # Assembly test
├── Documentation/
│   ├── GitHub/
│   │   ├── Architecture.md         # Internal module design
│   │   └── DeepDive.md             # In-depth technical details
│   └── Rust/
│       └── doc/                    # Cargo doc output
├── Cargo.toml
└── README.md
```

---

## In the Land Project 🔌

**Mist** provides the DNS isolation that secures the Land private network. The
served `editor.land` names resolve to loopback (`127.0.0.0/24`), every name
outside the zone is refused, and no query leaves the machine.

**Mist** is part of the networking/IPC connectivity stack alongside **Air** 🪁
(background daemon, uses Mist's resolver for its HTTP client) and **Vine** 🌿
(`gRPC` protocol layer).

### Integration 🔗

| Consumer        | How Mist is Used                                                                                                                   |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| **Mountain** ⛰️ | Starts the DNS server during application initialization and provides the port to other components via the `DNSPort` managed state. |
| **Air** 🪁      | Uses the `Resolver::Loopback` short-circuit for secure HTTP requests, configuring HTTP clients to use the local resolver.          |
| **SideCar** 🚃  | Spawns `Node.js` sidecars with DNS override configuration, ensuring all DNS queries go through the local server.                   |
| **Cocoon** 🦋   | The `Node.js` extension host resolves `editor.land` domains via the local DNS server and is a `WebSocket` `JSON`-RPC peer.         |
| **Sky** 🌌      | Browser workbench peer on the direct `WebSocket` `JSON`-RPC path.                                                                  |

### DNS Zone Configuration ⚙️

**Authoritative Zone: `editor.land.`** - `Zone::Record::Fn` builds every record
at TTL 300:

| Name                     | Type | Value                                                                                                                          |
| ------------------------ | ---- | ------------------------------------------------------------------------------------------------------------------------------ |
| `editor.land.`           | SOA  | `ns1.editor.land. hostmaster.editor.land.` serial `2025010100`, refresh `86400`, retry `7200`, expire `604800`, minimum `3600` |
| `editor.land.`           | NS   | `ns1.editor.land.`                                                                                                             |
| `ns1.editor.land.`       | A    | `127.0.0.1`                                                                                                                    |
| `editor.editor.land.`    | A    | `127.0.0.0`                                                                                                                    |
| `www.editor.land.`       | A    | `127.0.0.1`                                                                                                                    |
| `localhost.editor.land.` | A    | `127.0.0.2`                                                                                                                    |
| `sidecar.editor.land.`   | A    | `127.0.0.3`                                                                                                                    |
| `cocoon.editor.land.`    | A    | `127.0.0.4`                                                                                                                    |
| `editor.land.`           | A    | `127.0.0.1`                                                                                                                    |

**No Forwarding** - Mist has no allowlist and no forwarder. `Server::Build::Fn`
holds exactly one zone handler for `editor.land.`; every other name is answered
`REFUSED`.

**WebSocket Path** - `Configuration/Source/WebSocket/` runs a `JSON`-RPC channel
alongside the DNS server for the direct Sky↔Cocoon path:

- Every spawn generates a random 32-byte `SharedSecret` (`WebSocket::Secret`)
- Clients authenticate via the `X-Land-Secret` header, a `?secret=<hex>` query
  parameter, or a `Sec-WebSocket-Protocol` entry
- Connections presenting none of the three are rejected with `403 Forbidden`
  before any message is read
- `WebSocket::Serve` binds loopback only; `Timeout` bounds each request and
  `Pending` tracks the in-flight ones

---

## Getting Started 🚀

### Prerequisites 📦

- **Rust** 1.85.0 or later (edition 2024)
- No system DNS configuration required - Mist binds to `127.0.0.1` only

### Build 📦

```bash
cd Element/Mist
cargo build -p Mist              # no DNS server or WebSocket; hickory not compiled
cargo build -p Mist --features DNS
cargo build -p Mist --features WebSocket
cargo build -p Mist --all-features
```

### Test 🧪

```bash
# Run all tests (Assembly + Boundary; DNS suites are feature-gated)
cargo test -p Mist

# Run the DNS unit tests and integration suite
cargo test -p Mist --features DNS

# Run the integration suite alone (requires the DNS feature)
cargo test -p Mist --features DNS --test Integration

# Run the assembly test
cargo test -p Mist --test Assembly

# Run with logging
RUST_LOG=debug cargo test
```

### As a Library 📦

```rust
use Mist::Function::{Port, Start};

// Start on preferred port 5380; falls back to an OS-assigned port.
// Requires the `DNS` feature and `MistDNS=Enabled` in the environment.
let Bound = Start::Fn(5380)?;

// Read the port later from the global (`Mist::Function::DNSPort::Const` is the OnceCell itself)
let Live = Port::Fn();

println!("DNS server running on 127.0.0.1:{}", Live);
```

### Creating a DNS Resolver 🔍

```rust
use Mist::Resolver::{Land, Loopback};

let Port = Mist::Function::Port::Fn();

// In-zone short-circuit for a reqwest DNS override
let Resolver = Loopback::Struct::New(Port);

// The loopback resolver for Mist's own DNS server
let LandResolver = Land::Fn(Port);
```

### Key Dependencies 🧩

| Crate                                  | Purpose                                                                            |
| -------------------------------------- | ---------------------------------------------------------------------------------- |
| `hickory-server`                       | DNS server implementation (optional, `DNS` feature only)                           |
| `hickory-proto`                        | DNS protocol implementation (optional, `DNS` feature only)                         |
| `tokio`                                | Async runtime (`DNS` or `WebSocket` feature)                                       |
| `tokio-tungstenite`                    | `WebSocket` protocol for the Sky↔Cocoon transport (optional, `WebSocket` feature)  |
| `futures-util`                         | Stream/sink combinators for the `WebSocket` server (optional, `WebSocket` feature) |
| `serde_json`                           | `JSON`-RPC messages and rows (optional, `WebSocket` feature)                       |
| `hex`                                  | Hex encoding for the `WebSocket` shared secret (optional, `WebSocket` feature)     |
| `rand`                                 | Shared-secret generation (optional, `WebSocket` feature)                           |
| `anyhow`                               | Error handling (`DNS` or `WebSocket` feature)                                      |
| `tracing`                              | Logging and instrumentation (`DNS` or `WebSocket` feature)                         |
| `once_cell`                            | Thread-safe lazy initialization (`DNSPort`, `DNS` feature only)                    |
| `reqwest`                              | HTTP client with DNS integration (optional, `DNS` feature only)                    |
| `Common`                               | Shared workspace types (workspace-internal crate)                                  |
| `bbtree`                               | Ordered table substrate (optional, `WebSocket` feature)                            |
| `Lexeme`, `Compositional`, `Composite` | Workspace substrates, macros and the catalogue                                     |

---

## Security 🔒

Mist enforces security at multiple layers:

| Layer                 | Mechanism                                                                                                                                                              |
| --------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Network isolation** | The served `editor.land` names resolve to `127.0.0.0/24`, preventing any external network access for private services.                                                 |
| **Explicit refusal**  | Mist forwards nothing: there is no allowlist and no forwarder, so any name outside `editor.land.` is answered `REFUSED`.                                               |
| **Loopback binding**  | Both the DNS server and the `WebSocket` server only bind to `127.0.0.1`/loopback, preventing external access.                                                          |
| **WebSocket auth**    | Every spawn's `SharedSecret` (32 random bytes) is required on the upgrade request; unauthenticated connections receive `403 Forbidden` before any RPC message is read. |

---

## Compatibility 🔌

Mist is designed to be compatible with:

| Target          | Integration                                                                                                    |
| --------------- | -------------------------------------------------------------------------------------------------------------- |
| **Mountain** ⛰️ | Starts the DNS server at initialization and distributes `DNSPort` via managed state                            |
| **Air** 🪁      | Uses `Resolver::Loopback::Struct::New` as `reqwest` DNS override for secure HTTP requests                      |
| **Cocoon** 🦋   | Resolves `editor.land` domains through the local DNS server for `gRPC` IPC; also a `WebSocket` `JSON`-RPC peer |
| **Sky** 🌌      | Browser workbench peer on the direct `WebSocket` `JSON`-RPC path                                               |
| **SideCar** 🚃  | Spawns `Node.js` sidecars with DNS override pointing at the local server                                       |

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.mist.editor.land/)** 📖
- [Architecture](https://github.com/CodeEditorLand/Mist/tree/Current/Documentation/GitHub/Architecture.md) -
  DNS zone, the refusal boundary and the WebSocket transport
- [Deep Dive](https://github.com/CodeEditorLand/Mist/tree/Current/Documentation/GitHub/DeepDive.md) -
  in-depth technical details

---

## Related Documentation 📖

- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Mist/tree/Current/CHANGELOG.md) -
  version history
- **Air** 🪁 - background daemon that consumes Mist for HTTP client DNS -
  [GitHub](https://github.com/CodeEditorLand/Air)
- **Vine** 🌿 - `gRPC` protocol layer -
  [GitHub](https://github.com/CodeEditorLand/Vine)
- **Mountain** ⛰️ - main application process -
  [GitHub](https://github.com/CodeEditorLand/Mountain)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the [`LICENSE`](https://github.com/CodeEditorLand/Mist/tree/Current/LICENSE)
file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Mist/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Mist) |
[Report an Issue](https://github.com/CodeEditorLand/Mist/issues) |
[Security Policy](https://github.com/CodeEditorLand/Mist/security/policy)
