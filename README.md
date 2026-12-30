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

# [**Mist**][Mist] 🌫️

**Plane / Owner** - Product plane, owner [`Mist`][Mist] 🌫️: consumes
observed/classified `RouteState` rows and generated contracts; never reads
`Research/Keys`, driver crates or `Research/` artifacts; boundary audited by
`Maintain::Boundary` (`MaintainBoundary` / `ElementBoundary` gates).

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

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Getting Started](#getting-started)
9. [Security](#security)
10. [Compatibility](#compatibility)
11. [API Reference](#api-reference)
12. [Related Documentation](#related-documentation)
13. [License](#license)
14. [Changelog](#changelog)
15. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**Mist**][Mist] 🌫️ is the local DNS and `WebSocket` transport Element for the
[**Land**][Land] 🏞️ Code Editor. It is a `Rust` library with no binary target,
embedded by [**Mountain**][Mountain] ⛰️, [**Air**][Air] 🪁 and
[**Grove**][Grove] 🌳; [**Wind**][Wind] 🍃 implements the browser-side
`WebSocket` client. It serves the authoritative `editor.land` zone on loopback
and runs the local `JSON`-RPC `WebSocket` transport for the direct
workbench/backend path.

The served `editor.land` names resolve to loopback (`127.0.0.0/24`). A name
inside `editor.land.` with no matching record is answered `NXDOMAIN`, and every
name outside the zone is refused. There is no wildcard record, no allowlist and
no upstream forwarder, so no query leaves the machine. AXFR transfers are
denied, and the zone carries no DNSSEC signing.

For the editor, [**Mist**][Mist] 🌫️ gives its own components private names that
stay on the machine. `editor.land` lookups resolve to loopback, and nothing is
forwarded to public resolvers. The local `WebSocket` transport gives the
workbench and the backend a direct `JSON`-RPC path, with a per-spawn shared
secret and a typed method registry.

Both servers bind to loopback only. When a secret is configured, every
`WebSocket` upgrade must present the per-spawn shared secret; a connection
without it is rejected with `403 Forbidden` before any message is read.

The DNS server is opt-in and test-focused. The `DNS` Cargo feature is off by
default and compiles the Hickory-backed server, zone and resolvers. Starting the
server also requires `MistDNS=Enabled` in the runtime environment. Without the
feature, `Mist::Function::Port::Fn()` returns `0` and no hickory dependency is
built.

The `WebSocket` feature is also off by default. It compiles the `JSON`-RPC
transport. Without either feature, only `Template`, `Assembly`, `Boundary` and
`Function` (`Port::Fn`) are built.

**[Mist][Mist] 🌫️ is engineered to:**

1. **Serve the zone authoritatively.** Hold one zone handler for `editor.land.`
   built from its SOA, NS and A records at TTL `300`, so in-zone queries get
   authoritative answers. The zone contains explicit names only.
2. **Refuse everything else.** No allowlist and no forwarder: any name outside
   `editor.land.` has no zone handler and is answered `REFUSED`; an unmatched
   in-zone name is answered `NXDOMAIN`.
3. **Carry the local `WebSocket` transport.** Run a local `JSON`-RPC `WebSocket`
   transport with shared-secret authentication on every upgrade request, a typed
   method registry and a per-request deadline.
4. **Resolve locally for consumers.** Short-circuit `*.editor.land` to
   `127.0.0.1` for a `reqwest` DNS override and keep the DNS server bound to
   loopback only.

---

## Key Features 🌫️

- **Authoritative zone.**

    The server holds the records for `editor.land` and answers in-zone queries
    itself. It builds the SOA, NS and A records at TTL `300` and loads them into
    one in-memory zone handler. The zone has explicit names only: there is no
    wildcard record. A custom-origin handler is also available; it refuses a
    record set with no SOA, a record whose name is outside the origin, and a SOA
    that is not at the apex.

- **Explicit refusal.**

    Nothing is forwarded. The server holds exactly one zone handler for
    `editor.land.`, so every name outside the zone is answered `REFUSED`. A name
    inside `editor.land.` with no matching record is answered `NXDOMAIN`. There
    is no allowlist and no forwarder. AXFR transfers are denied
    (`AxfrPolicy::Deny`) and the zone has no DNSSEC signing: the records are
    plain SOA, NS and A rdata with no `RRSIG` or `DNSKEY`.

- **Loopback binding.**

    The DNS server binds UDP and TCP to `127.0.0.1` only. The `WebSocket`
    listener binds `127.0.0.1:<Port>`. No external host can query either server.

- **Dynamic port allocation.**

    The server prefers the port it is given on `127.0.0.1` and falls back to an
    OS-assigned ephemeral port. It reports the port it actually bound, so
    callers never advertise an unbound server. [`Mountain`][Mountain] ⛰️ prefers
    `Start::Fn(5380)` and falls back to `Start::Fn(0)` on error.

- **Async server.**

    The Hickory DNS server runs asynchronously over the loopback UDP and TCP
    listeners. `Server::Serve::Fn` is the async bind-and-serve path: it checks
    the requested address, the bound UDP socket and the bound TCP listener are
    loopback, registers both sockets and awaits `block_until_done`.

- **WebSocket transport.**

    A local `JSON`-RPC channel carries the direct workbench/backend path. Every
    spawn gets a random 32-byte shared secret, hex-encoded as 64 lowercase
    characters. Clients present it as an `X-Land-Secret` header, a
    `?secret=<hex>` query parameter, or a `Sec-WebSocket-Protocol` entry.
    Browsers use the subprotocol entry because they cannot set custom upgrade
    headers. Connections without a matching secret are rejected with
    `403 Forbidden` before any message is read; the comparison is constant-time.
    `Serve::Fn` enforces the secret with `Secret:Some`; `Secret:None` accepts
    every loopback connection unchecked. The wire protocol is a `JSON` envelope
    per text frame, with `JSON`-RPC 2.0 batches and notifications.

- **Typed invoke surface.**

    The channel dispatches methods through a typed registry with per-method
    handlers and a catch-all fallback. Each request has a deadline, and failures
    are reported as typed errors (`Timeout`, `Cancelled`, `ConnectionClosed`,
    `SendFailed`) flattened to strings at the transport boundary.
    `LAND_MIST_WS_TIMEOUT_MS` overrides the default `30 s` deadline; a zero
    value falls back to one second with a warning.

- **DNS resolver.**

    `Resolver::Loopback` answers `editor.land` and `*.editor.land` with
    `127.0.0.1` for a `reqwest` DNS override; other names fall through to the
    system resolver. `Resolver::Land::Fn(<Port>)` builds a `Resolver::Tokio`
    struct that queries the local DNS server over UDP with one retry on timeout
    and DNS-over-TCP fallback on a truncated reply. It follows CNAME chains with
    a loop bound, queries `A` and `AAAA`, supports typed record lookups through
    `ResolveRecords`, caches positive address answers for the minimum answer
    TTL, and opts in to search domains and `/etc/hosts`-style entries through
    `WithSearchDomains` and `WithHosts`. It performs no DNSSEC validation and
    never contacts an address other than `127.0.0.1:<Port>`.

---

## Core Architecture Principles 🏗️

| Principle                   | Description                                                                                                                                                                         | Key Components                                        |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------- |
| **Network Isolation**       | All `editor.land` resolution stays local. The server binds to `127.0.0.1` only, the zone resolves to loopback addresses in `127.0.0.0/24`, and nothing is forwarded.                | `Server`, `Zone`, `ForwardSecurity`                   |
| **Explicit Refusal**        | Any name outside `editor.land.` has no zone handler and is answered `REFUSED`; there is no allowlist and no forwarder. An unmatched in-zone name is answered `NXDOMAIN`.            | `ForwardSecurity`, `Server::Build`, `Zone::Authority` |
| **Explicit Zone**           | The zone holds explicit names only: no wildcard record, no DNSSEC signing (`RRSIG`/`DNSKEY`), and AXFR transfers are denied (`AxfrPolicy::Deny`).                                   | `Zone::Authority`, `Zone::Handler`, `Zone::Record`    |
| **Authenticated Transport** | When a secret is configured, the `WebSocket` `JSON`-RPC channel requires a per-spawn shared secret on every upgrade request; connections without it are refused before any message. | `WebSocket`, `Authorize`, `Secret`, `Credential`      |
| **Minimal Surface**         | A library-only crate with a flat module structure and no unnecessary abstractions. Each module has a single, well-defined responsibility with a clear public API.                   | `Library`, `Function`, `Server`, `Zone`, `Resolver`   |
| **Composability**           | An independent resolver for other Land components: a consumer creates a resolver pointed at the local DNS server without additional configuration.                                  | `Resolver::Loopback`, `Resolver::Land`                |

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
        Air["Air 🪁\nHTTP client with Loopback resolver"]:::consumer
        Grove["Grove 🌳\nMistTransport client"]:::consumer
        Wind["Wind 🍃\nMistWebSocketTransport client"]:::consumer
        Sky["Sky 🌌\nbrowser workbench (through Wind)"]:::consumer
    end

    subgraph MIST["Mist 🌫️ - Local DNS + WebSocket Server (127.0.0.1:PORT)"]
        direction TB
        Server["Server - Hickory DNS\nUDP + TCP listeners on loopback"]:::mist
        Zone["Zone - Authoritative Zone\nSOA/NS/A for editor.land"]:::zone
        Refuse["ForwardSecurity - no forwarder\nout-of-zone → REFUSED"]:::refuse
        Resolver["Resolver - Loopback DNS client\nLand/Tokio"]:::mist
        WSTransport["WebSocket - JSON-RPC transport\nshared-secret auth"]:::mist

        Server --> Zone
        Server --> Refuse
        Resolver -->|"Tokio UDP query, TCP on TC"| Server
    end

    Other["Any name outside editor.land."]:::external

    Mountain -->|"starts in-process + DNSPort"| Server
    Mountain -->|"starts on 127.0.0.1:5051"| WSTransport
    Air -->|"reqwest DNS override"| Resolver
    Grove -->|"JSON-RPC"| WSTransport
    Wind -->|"JSON-RPC"| WSTransport
    Sky -->|"through Wind"| Wind
    Other -->|"no zone handler"| Refuse
```

**Connection paths:**

| Path                                      | Protocol                                                              | Use Case                                                                                                                                                       |
| ----------------------------------------- | --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Mountain][Mountain] ⛰️ → [Mist][Mist] 🌫️ | In-process `Start::Fn(5380)` (fallback `Start::Fn(0)`) + port handoff | Application initialization; stores the bound port in `DNSPort` managed state                                                                                   |
| [Mountain][Mountain] ⛰️ → [Mist][Mist] 🌫️ | `WebSocket::Serve::Fn` on `127.0.0.1:5051`                            | Starts the `WebSocket` server when `TierWebSocket=Mist`; exposes `MountainWebSocketSecret` and `MountainWebSocketPort`; bridges methods to `MountainIPCInvoke` |
| [Air][Air] 🪁 → [Mist][Mist] 🌫️            | `Resolver::Loopback` (`reqwest`) under `MistDNS`                      | HTTP client DNS configured to use the local resolver                                                                                                           |
| [Grove][Grove] 🌳 → [Mist][Mist] 🌫️        | `MistTransport` over `JSON`-RPC `WebSocket`                           | Native extension host client; dials `ws://127.0.0.1:<port>` with the shared secret when present                                                                |
| [Wind][Wind] 🍃 → [Mist][Mist] 🌫️          | `MistWebSocketTransport` over `JSON`-RPC `WebSocket`                  | Browser-side client; [`Sky`][Sky] 🌌 initializes the `WebSocket` through [Wind][Wind]'s bootstrap                                                               |
| Resolver::Tokio → [Mist][Mist] 🌫️         | DNS over UDP with TCP fallback to `127.0.0.1:<Port>`                  | Loopback `A`/`AAAA` and typed record queries from `Resolver::Land`                                                                                             |
| [Mist][Mist] 🌫️ → in-zone unknown         | DNS `NXDOMAIN`                                                        | The zone has no wildcard record                                                                                                                                |
| [Mist][Mist] 🌫️ → out-of-zone             | DNS `REFUSED`                                                         | No allowlist, no forwarder: nothing is resolved externally                                                                                                     |
| [Mist][Mist] 🌫️ → AXFR                    | DNS `AXFR` denied                                                     | `AxfrPolicy::Deny` on the zone handler                                                                                                                         |

---

## Key Components 🧩

| Component                | Path                                                    | Description                                                                                                                                                                                                 |
| ------------------------ | ------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry            | `Configuration/Source/Library.rs`                       | Module index and feature gates; declares `Template`, `Assembly`, `Boundary` and `Function` always; `DNS` adds `Server`, `Zone`, `Resolver`, `ForwardSecurity` and `Test`; `WebSocket` adds the transport.   |
| Function                 | `Configuration/Source/Function.rs`                      | Crate-root DNS entry points and the process-wide `DNSPort` cell.                                                                                                                                            |
| Function Start           | `Configuration/Source/Function/Start.rs`                | `Start::Fn(<PreferredPort>)`: gate on `MistDNS`, bind UDP/TCP on loopback, build the catalog, spawn the detached server and report the bound port.                                                          |
| Function Port            | `Configuration/Source/Function/Port.rs`                 | `Port::Fn() -> u16`: the bound port, or `0` before start and without the `DNS` feature.                                                                                                                     |
| Function Enabled         | `Configuration/Source/Function/Enabled.rs`              | `Enabled::Fn() -> bool`: reads `MistDNS` from the runtime environment, then the compile-time value.                                                                                                         |
| Function Enabled Value   | `Configuration/Source/Function/Enabled_Value.rs`        | `Enabled_Value::Fn`: accepts `Enabled`, `enabled`, `1`, `true`, `On` and `on`.                                                                                                                              |
| Function DNSPort         | `Configuration/Source/Function/DNSPort.rs`              | `DNSPort::Const`: write-once `OnceCell<u16>`.                                                                                                                                                               |
| Function Deliver Startup | `Configuration/Source/Function/DeliverStartupReport.rs` | Delivers the bound port or error to `Start::Fn`.                                                                                                                                                            |
| Assembly                 | `Configuration/Source/Assembly.rs`                      | `Composite` assembly: materials `Zone`, `Resolver`, `WebSocket` and `ForwardSecurity`; requires `clock` and `socket`; provides `dns`.                                                                       |
| Template                 | `Configuration/Source/Template.rs`                      | Local `L!` lexemes (`Header_Text`, `Query_Option`).                                                                                                                                                         |
| Boundary                 | `Configuration/Source/Boundary.rs`                      | Product-plane boundary gate.                                                                                                                                                                                |
| DNS Server               | `Configuration/Source/Server.rs`                        | Declares the `Build` and `Serve` child modules.                                                                                                                                                             |
| Server Build             | `Configuration/Source/Server/Build.rs`                  | The catalog: one zone handler for `editor.land.`, nothing else.                                                                                                                                             |
| Server Serve             | `Configuration/Source/Server/Serve.rs`                  | Loopback UDP and TCP bind and serve; the async bind-and-serve path.                                                                                                                                         |
| Server Serve Const       | `Configuration/Source/Server/Serve/Const.rs`            | TCP response buffer capacity (`65_535`).                                                                                                                                                                    |
| Zone                     | `Configuration/Source/Zone.rs`                          | Declares `Authority`, `Custom`, `Handler` and `Record`.                                                                                                                                                     |
| Zone Authority           | `Configuration/Source/Zone/Authority.rs`                | The `editor.land.` primary handler, built with `AxfrPolicy::Deny`.                                                                                                                                          |
| Zone Custom              | `Configuration/Source/Zone/Custom.rs`                   | A primary handler for an arbitrary origin; refuses a record set with no SOA, a record outside the origin and a SOA not at the apex.                                                                         |
| Zone Handler             | `Configuration/Source/Zone/Handler.rs`                  | Loads records into an `InMemoryZoneHandler`; requires an apex SOA and denies AXFR.                                                                                                                          |
| Zone Record              | `Configuration/Source/Zone/Record.rs`                   | Builds the SOA, NS and A records for `editor.land.` at TTL `300`; explicit names, no DNSSEC.                                                                                                                |
| Forward Security         | `Configuration/Source/ForwardSecurity.rs`               | The DNS forward boundary: documentation-only; no allowlist and no forwarder; out-of-zone names are refused.                                                                                                 |
| DNS Resolver             | `Configuration/Source/Resolver.rs`                      | Declares the `Loopback`, `Land` and `Tokio` child modules.                                                                                                                                                  |
| Resolver Loopback        | `Configuration/Source/Resolver/Loopback.rs`             | `reqwest::dns::Resolve` short-circuit: `editor.land` and `*.editor.land` answer `127.0.0.1`; out-of-zone names yield no address.                                                                            |
| Resolver Land            | `Configuration/Source/Resolver/Land.rs`                 | Builds the `Resolver::Tokio` struct that queries `127.0.0.1:<Port>`.                                                                                                                                        |
| Resolver Tokio           | `Configuration/Source/Resolver/Tokio.rs`                | Loopback DNS client resolver: UDP retry, TCP fallback on TC, CNAME following, `A`/`AAAA` and typed records, TTL cache, opt-in search/hosts; no DNSSEC validation.                                           |
| WebSocket                | `Configuration/Source/WebSocket.rs`                     | `JSON`-RPC over `WebSocket`; re-exports `Dispatch` and `Runtime`.                                                                                                                                           |
| WebSocket Dispatch       | `Configuration/Source/WebSocket/Dispatch.rs`            | Router for `Authorize`, `Credential`, `Fallback`, `Handler` and `Registry`.                                                                                                                                 |
| WebSocket Runtime        | `Configuration/Source/WebSocket/Runtime.rs`             | Router for `Client`, `Connection`, `Error`, `Pending`, `Secret`, `Serve` and `Timeout`.                                                                                                                     |
| WebSocket Serve          | `Configuration/Source/WebSocket/Serve.rs`               | The loopback listener; `Secret:Some` enforces upgrade auth, `Secret:None` accepts every loopback connection unchecked; emits one `land:mist:server:start` telemetry event per bind (OTLP-only, dev-opt-in). |
| WebSocket Authorize      | `Configuration/Source/WebSocket/Authorize.rs`           | The upgrade gate: header, query parameter or subprotocol; otherwise `403 Forbidden`; echoes a matched subprotocol.                                                                                          |
| WebSocket Client         | `Configuration/Source/WebSocket/Client.rs`              | The client side: `Connect`, `ConnectWithSecret`, `invoke`, `notify`, `Reconnect` and `IsClosed`.                                                                                                            |
| WebSocket Connection     | `Configuration/Source/WebSocket/Connection.rs`          | One accepted connection: frames, batches and notifications.                                                                                                                                                 |
| WebSocket Credential     | `Configuration/Source/WebSocket/Credential.rs`          | Constant-time credential check.                                                                                                                                                                             |
| WebSocket Error          | `Configuration/Source/WebSocket/Error.rs`               | Typed invoke failures.                                                                                                                                                                                      |
| WebSocket Fallback       | `Configuration/Source/WebSocket/Fallback.rs`            | The catch-all handler; receives the method name alongside the params.                                                                                                                                       |
| WebSocket Handler        | `Configuration/Source/WebSocket/Handler.rs`             | The per-method handler type.                                                                                                                                                                                |
| WebSocket Pending        | `Configuration/Source/WebSocket/Pending.rs`             | The in-flight request map.                                                                                                                                                                                  |
| WebSocket Registry       | `Configuration/Source/WebSocket/Registry.rs`            | The method dispatch table and optional fallback.                                                                                                                                                            |
| WebSocket Secret         | `Configuration/Source/WebSocket/Secret.rs`              | The 32-byte per-spawn shared secret, hex-encoded as 64 lowercase characters.                                                                                                                                |
| WebSocket Timeout        | `Configuration/Source/WebSocket/Timeout.rs`             | The per-request deadline (`LAND_MIST_WS_TIMEOUT_MS`, default `30 s`).                                                                                                                                       |
| Test                     | `Configuration/Source/Test.rs`                          | The DNS startup tests.                                                                                                                                                                                      |
| Build                    | `Configuration/Build.rs`                                | Emits the package version and build identity.                                                                                                                                                               |
| Template Source          | `Source/Template.rs`                                    | Index-card template collected by `Maintain Template`.                                                                                                                                                       |
| Test Integration         | `Test/Integration.rs`                                   | The DNS integration suite (`DNS` feature).                                                                                                                                                                  |
| Test Assembly            | `Test/Assembly.rs`                                      | The assembly contract test.                                                                                                                                                                                 |
| Test Boundary            | `Test/Boundary.rs`                                      | The boundary gate tests.                                                                                                                                                                                    |

---

## Project Structure 🗺️

```text
Mist/
├── Configuration/
│   ├── Build.rs                    # Emits package version and build identity
│   └── Source/                     # Crate root (lib)
│       ├── Library.rs              # Module index and feature gates
│       ├── Function.rs             # Crate-root DNS entry points
│       ├── Function/
│       │   ├── Start.rs            # Start::Fn: gate, bind, catalog, report port
│       │   ├── Port.rs             # Port::Fn: bound port or 0
│       │   ├── Enabled.rs          # Enabled::Fn: read MistDNS
│       │   ├── Enabled_Value.rs    # Enabled_Value::Fn: parse MistDNS values
│       │   ├── DNSPort.rs          # DNSPort::Const: write-once port cell
│       │   └── DeliverStartupReport.rs
│       ├── Assembly.rs             # Mist's Composite assembly
│       ├── Boundary.rs             # Product-plane boundary gate
│       ├── Template.rs             # Mist's local lexemes
│       ├── Test.rs                 # DNS startup tests
│       ├── ForwardSecurity.rs      # Documentation-only forward boundary
│       ├── Server.rs               # Declares Build and Serve
│       ├── Server/
│       │   ├── Build.rs            # The catalog: one editor.land. handler
│       │   └── Serve.rs            # Loopback UDP + TCP bind and serve
│       ├── Zone.rs                 # Declares Authority, Custom, Handler, Record
│       ├── Zone/
│       │   ├── Authority.rs        # The editor.land. primary handler
│       │   ├── Custom.rs           # Arbitrary origin handler
│       │   ├── Handler.rs          # Load records, require apex SOA, deny AXFR
│       │   └── Record.rs           # SOA/NS/A records at TTL 300
│       ├── Resolver.rs             # Declares Loopback, Land, Tokio
│       ├── Resolver/
│       │   ├── Land.rs             # Builds Resolver::Tokio
│       │   ├── Loopback.rs         # reqwest short-circuit for editor.land
│       │   └── Tokio.rs            # Loopback DNS client: UDP/TCP, CNAME, cache
│       ├── WebSocket.rs            # JSON-RPC over WebSocket
│       └── WebSocket/
│           ├── Dispatch.rs         # Authorize, Credential, Fallback, Handler, Registry
│           ├── Runtime.rs          # Client, Connection, Error, Pending, Secret, Serve, Timeout
│           ├── Authorize.rs        # Upgrade gate: header, query or subprotocol
│           ├── Client.rs           # Client: connect, invoke, notify, reconnect
│           ├── Connection.rs       # One accepted connection: frames, batches, notifications
│           ├── Credential.rs       # Constant-time credential check
│           ├── Error.rs            # Typed invoke failures
│           ├── Fallback.rs         # Catch-all handler
│           ├── Handler.rs          # Per-method handler
│           ├── Pending.rs          # In-flight request map
│           ├── Registry.rs         # Method dispatch table and fallback
│           ├── Secret.rs           # 32-byte per-spawn shared secret
│           ├── Serve.rs            # Loopback listener
│           └── Timeout.rs          # Per-request deadline
├── Source/
│   └── Template.rs                 # Index-card template
├── Test/
│   ├── Integration.rs              # DNS integration suite (DNS feature)
│   ├── Integration/                # One leaf per integration test
│   ├── Assembly.rs                 # Assembly contract test
│   └── Boundary.rs                 # Boundary gate tests
├── Documentation/
│   ├── GitHub/
│   │   ├── README.md               # Element overview, source map and boundaries
│   │   ├── Architecture.md         # DNS zone, refusal boundary, WebSocket transport
│   │   └── DeepDive.md             # Module details, wire protocol and limits
│   └── Rust/
│       └── doc/                    # Cargo doc output
├── Cargo.toml
├── LICENSE
├── README.md
├── CHANGELOG.md
└── SECURITY.md
```

---

## In the Land Project 🔌

[**Mist**][Mist] 🌫️ provides the DNS isolation that secures the Land private
network and the local `WebSocket` transport used by the workbench/backend path.
The served `editor.land` names resolve to loopback (`127.0.0.0/24`), every name
outside the zone is refused, and no query leaves the machine.

[**Mist**][Mist] 🌫️ is part of the networking/IPC connectivity stack alongside
[**Air**][Air] 🪁 (background daemon, uses [Mist][Mist] 🌫️'s resolver for its
HTTP client) and [**Vine**][Vine] 🌿 (`gRPC` protocol layer).

### Integration 🔗

| Consumer                    | How [Mist][Mist] 🌫️ is Used                                                                                                                                                                                                                                                                                                                                 |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Starts the DNS server in-process with `Start::Fn(5380)` (fallback `Start::Fn(0)`) and stores the bound port in `DNSPort` managed state; starts the `WebSocket` server on `127.0.0.1:5051` when `TierWebSocket=Mist`, exposes `MountainWebSocketSecret` and `MountainWebSocketPort`, and registers a fallback that bridges methods into `MountainIPCInvoke`. |
| [**Air**][Air] 🪁            | Attaches `Mist::Resolver::Loopback::Struct::New(<DNSPort>)` as the `reqwest` DNS override under its `MistDNS` feature when `Mist::Function::Enabled::Fn()` holds.                                                                                                                                                                                           |
| [**Grove**][Grove] 🌳        | Enables its `websocket` feature and connects through `Transport::Channel::MistTransport`, dialing `ws://127.0.0.1:<port>` with the secret from `MountainWebSocketSecret` when present.                                                                                                                                                                      |
| [**Wind**][Wind] 🍃          | Carries the browser-side `MistWebSocketTransport`; [`Sky`][Sky] 🌌 initializes the [Mist][Mist] 🌫️ `WebSocket` through [Wind][Wind]'s bootstrap.                                                                                                                                                                                                             |
| [**Sky**][Sky] 🌌            | Browser workbench that reaches the [Mist][Mist] 🌫️ `WebSocket` through [`Wind`][Wind] 🍃's bootstrap.                                                                                                                                                                                                                                                        |
| [**SideCar**][SideCar] 🚃    | Separate Element; vendors `Node.js` runtimes and does not depend on [`Mist`][Mist] 🌫️.                                                                                                                                                                                                                                                                      |

[`SideCar`][SideCar] 🚃 is not a DNS consumer. [`Cocoon`][Cocoon] 🦋 is not a
consumer of [`Mist`][Mist] 🌫️ and does not resolve `editor.land` through it.

### DNS Zone Configuration ⚙️

**Authoritative Zone: `editor.land.`** - `Zone::Record::Fn` builds every record
at TTL `300`:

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

The zone has no wildcard record. A name inside `editor.land.` with no matching
record is answered `NXDOMAIN`; any name outside `editor.land.` is answered
`REFUSED`. The zone has no DNSSEC signing: `Zone::Record::Fn` produces plain
SOA, NS and A rdata and no `RRSIG` or `DNSKEY`. AXFR transfers are denied
(`AxfrPolicy::Deny`).

**No Forwarding** - [Mist][Mist] 🌫️ has no allowlist and no forwarder.
`Server::Build::Fn` holds exactly one zone handler for `editor.land.`; every
other name is answered `REFUSED`.

**WebSocket Path 🔌** - `Configuration/Source/WebSocket/` runs a `JSON`-RPC
channel alongside the DNS server for the direct workbench/backend path:

- Every spawn generates a random 32-byte shared secret (`WebSocket::Secret`),
  hex-encoded as 64 lowercase characters
- Clients authenticate via the `X-Land-Secret` header, a `?secret=<hex>` query
  parameter, or a `Sec-WebSocket-Protocol` entry; browsers use the subprotocol
  entry because they cannot set custom upgrade headers
- Connections presenting none of the three are rejected with `403 Forbidden`
  before any message is read; the comparison is constant-time
  (`WebSocket::Credential::Fn`)
- `WebSocket::Serve` binds loopback only; `Secret:Some` enforces the upgrade
  gate and `Secret:None` accepts every loopback connection unchecked
- Text frames are `JSON` envelopes with `JSON`-RPC 2.0 batches and
  notifications; binary frames are logged and ignored
- `WebSocket::Registry` maps method names to handlers and holds an optional
  fallback; an unregistered method with no fallback answers
  `Unknown method: <Method>`
- `Timeout` bounds each request with `LAND_MIST_WS_TIMEOUT_MS` (default `30 s`;
  zero falls back to one second with a warning), and `Pending` tracks the
  in-flight requests
- [`Mountain`][Mountain] ⛰️ starts the server on `127.0.0.1:5051` when
  `TierWebSocket=Mist`, registers a fallback that bridges methods into
  `MountainIPCInvoke`, and exposes the secret as `MountainWebSocketSecret`
- [`Grove`][Grove] 🌳 connects through `Transport::Channel::MistTransport`;
  [`Wind`][Wind] 🍃 carries the browser-side `MistWebSocketTransport`

---

## Getting Started 🚀

### Prerequisites 📦

- **Rust** 1.85.0 or later (edition 2024)
- No system DNS configuration required - [Mist][Mist] 🌫️ binds to `127.0.0.1`
  only
- **Library only** - [Mist][Mist] 🌫️ has no binary target; it is embedded by its
  consumers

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

# Run the boundary test
cargo test -p Mist --test Boundary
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
| `tokio-tungstenite`                    | `WebSocket` protocol for the JSON-RPC transport (optional, `WebSocket` feature)    |
| `futures-util`                         | Stream/sink combinators for the `WebSocket` server (optional, `WebSocket` feature) |
| `serde_json`                           | `JSON`-RPC messages and values (optional, `WebSocket` feature)                     |
| `hex`                                  | Hex encoding for the `WebSocket` shared secret (optional, `WebSocket` feature)     |
| `rand`                                 | Shared-secret generation (optional, `WebSocket` feature)                           |
| `anyhow`                               | Error handling (`DNS` or `WebSocket` feature)                                      |
| `tracing`                              | Logging and instrumentation (`DNS` or `WebSocket` feature)                         |
| `once_cell`                            | Thread-safe lazy initialization (`DNSPort`, `DNS` feature only)                    |
| `reqwest`                              | HTTP client with DNS integration (optional, `DNS` feature only)                    |
| [`Common`][Common] 🧑🏻‍🏭                | Shared workspace types (workspace-internal crate)                                  |
| `bbtree`                               | Ordered table substrate (optional, `WebSocket` feature)                            |
| `Lexeme`, `Compositional`, `Composite` | Workspace substrates, macros and the catalogue                                     |

---

## Security 🔒

[Mist][Mist] 🌫️ enforces security at multiple layers:

| Layer                 | Mechanism                                                                                                                                                                                                                                                                                 |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Network isolation** | The served `editor.land` names resolve to loopback addresses in `127.0.0.0/24`. The zone has no wildcard record; an unmatched in-zone name is answered `NXDOMAIN`.                                                                                                                        |
| **Explicit refusal**  | [Mist][Mist] 🌫️ forwards nothing: there is no allowlist and no forwarder, so any name outside `editor.land.` is answered `REFUSED`. AXFR transfers are denied and the zone has no DNSSEC signing.                                                                                         |
| **Loopback binding**  | Both the DNS server and the `WebSocket` server bind to `127.0.0.1`/loopback only, preventing external access. `Server::Serve::Fn` checks the requested address, the bound UDP socket and the bound TCP listener are loopback.                                                             |
| **WebSocket auth**    | Every spawn's 32-byte shared secret is required on the upgrade request when `Secret:Some` is passed; unauthenticated connections receive `403 Forbidden` before any RPC message is read. The comparison is constant-time; the header, query parameter and subprotocol are the only forms. |
| **Feature gates**     | The `DNS` and `WebSocket` Cargo features are off by default. Starting the DNS server also requires `MistDNS=Enabled` in the runtime environment. Without `DNS`, `Port::Fn()` returns `0` and no hickory dependency is compiled.                                                           |

---

## Compatibility 🔌

[Mist][Mist] 🌫️ is designed to be compatible with:

| Target                      | Integration                                                                                                                                                                                                                                                                                                                          |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [**Mountain**][Mountain] ⛰️ | Starts the DNS server in-process with `Start::Fn(5380)` (fallback `Start::Fn(0)`) and distributes the bound port in `DNSPort` managed state; starts the `WebSocket` server on `127.0.0.1:5051` when `TierWebSocket=Mist`, exposes `MountainWebSocketSecret` and `MountainWebSocketPort`, and bridges methods to `MountainIPCInvoke`. |
| [**Air**][Air] 🪁            | Uses `Resolver::Loopback::Struct::New` as the `reqwest` DNS override for secure HTTP requests under its `MistDNS` feature.                                                                                                                                                                                                           |
| [**Grove**][Grove] 🌳        | Connects through `Transport::Channel::MistTransport` with its `websocket` feature; dials `ws://127.0.0.1:<port>` with the shared secret when `MountainWebSocketSecret` is present.                                                                                                                                                   |
| [**Wind**][Wind] 🍃          | Carries the browser-side `MistWebSocketTransport`; [`Sky`][Sky] 🌌 initializes the [Mist][Mist] 🌫️ `WebSocket` through [Wind][Wind]'s bootstrap.                                                                                                                                                                                      |
| [**SideCar**][SideCar] 🚃    | Separate Element; vendors `Node.js` runtimes and does not depend on [`Mist`][Mist] 🌫️.                                                                                                                                                                                                                                               |

[`SideCar`][SideCar] 🚃 and [`Cocoon`][Cocoon] 🦋 are separate Elements; neither
depends on [`Mist`][Mist] 🌫️ or resolves `editor.land` through it.

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.mist.editor.land/)** 📖
- [Documentation Index](https://github.com/CodeEditorLand/Mist/tree/Current/Documentation/GitHub/README.md) -
  Element overview, source map, boundaries and related Elements
- [Architecture](https://github.com/CodeEditorLand/Mist/tree/Current/Documentation/GitHub/Architecture.md) -
  DNS zone, the refusal boundary, the `WebSocket` transport and the startup
  sequence
- [Deep Dive](https://github.com/CodeEditorLand/Mist/tree/Current/Documentation/GitHub/DeepDive.md) -
  module details, data flow, wire protocol, integration points, configuration
  and limits

---

## Related Documentation 📖

- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Mist/tree/Current/CHANGELOG.md) -
  version history
- [RustInfrastructure](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RustInfrastructure.md) -
  `Rust` backend components
- [Shim](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Shim.md) -
  deep-shim interception system
- [**Air**][Air] 🪁 - background daemon that consumes [Mist][Mist] 🌫️ for HTTP
  client DNS - [GitHub](https://github.com/CodeEditorLand/Air)
- [**Grove**][Grove] 🌳 - native extension host with the `MistTransport`
  `WebSocket` client - [GitHub](https://github.com/CodeEditorLand/Grove)
- [**Mountain**][Mountain] ⛰️ - main application process; starts the DNS and
  `WebSocket` servers - [GitHub](https://github.com/CodeEditorLand/Mountain)
- [**Wind**][Wind] 🍃 - browser bridge with the `MistWebSocketTransport`
  client - [GitHub](https://github.com/CodeEditorLand/Wind)
- [**Vine**][Vine] 🌿 - `gRPC` protocol layer -
  [GitHub](https://github.com/CodeEditorLand/Vine)
- [**SideCar**][SideCar] 🚃 - separate Element that vendors `Node.js` runtimes;
  does not depend on [Mist][Mist] 🌫️ -
  [GitHub](https://github.com/CodeEditorLand/SideCar)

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

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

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

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Mist) |
[Report an Issue](https://github.com/CodeEditorLand/Mist/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
