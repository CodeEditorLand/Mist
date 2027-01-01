# [`Mist`][Mist] 🌫️ - Local DNS and WebSocket Element

[`Mist`][Mist] 🌫️ serves the authoritative `editor.land` DNS zone on loopback
and runs the local `JSON-RPC` `WebSocket` transport used for the direct
workbench/backend path. It is a `Rust` library embedded by
[`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, and [`Grove`][Grove] 🌳;
[`Wind`][Wind] 🍃 implements the browser-side WebSocket client.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Shape](#shape)
3. [Source Map](#source-map)
4. [Boundaries](#boundaries)
5. [Documentation](#documentation)
6. [Related Elements](#related-elements)
7. [Shim Compatibility](#shim-compatibility)

---

## Overview 📋

- **Authoritative DNS.** [`Mist`][Mist] 🌫️ serves the `editor.land.` zone from
  one zone handler built from the SOA, NS, and A records in
  `Configuration/Source/Zone/Record.rs`. The served names resolve to loopback
  addresses.
- **Explicit refusal.** There is no allowlist and no upstream forwarder. Any
  name outside `editor.land.` has no zone handler and is answered `REFUSED`.
- **Loopback binding.** The DNS server binds UDP and TCP to `127.0.0.1` only;
  the WebSocket server binds `127.0.0.1:<Port>` only.
- **Local WebSocket transport.** [`Mist`][Mist] 🌫️ carries the `JSON-RPC`
  `WebSocket` transport with a per-spawn shared secret, a typed method registry,
  and a per-request deadline.
- **Opt-in features.** The `DNS` and `WebSocket` Cargo features are both off by
  default. Starting the DNS server also requires `MistDNS=Enabled` in the
  runtime environment.

[`Mist`][Mist] 🌫️ is a separate Element from [`SideCar`][SideCar] 🚃.
[`SideCar`][SideCar] 🚃 vendors `Node.js` runtimes and does not depend on
[`Mist`][Mist] 🌫️.

---

## Shape 🧱

| Attribute        | Value                                                                                                                           |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Language         | `Rust` (edition 2024)                                                                                                           |
| Crate            | [`Mist`][Mist] 🌫️ (library only; no binary target)                                                                              |
| Features         | `DNS`, `WebSocket` (both off by default)                                                                                        |
| Preferred port   | `5380` (UDP + TCP); falls back to an OS-assigned ephemeral port                                                                 |
| Runtime gate     | `MistDNS=Enabled` (also `1`, `true`, `On`) for `Function::Start::Fn`                                                            |
| Workspace crates | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Compositional`, `Lexeme`                                                                   |
| Consumers        | [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, [`Grove`][Grove] 🌳, [`Wind`][Wind] 🍃 (and [`Sky`][Sky] 🌌 through [`Wind`][Wind]) |
| Build            | Land build pipeline (`Maintain Build --Variant <name>`); the crate also builds with `cargo build -p Mist`                       |

### Entry Points 🚪

| Entry Point                                                | Purpose                                                                                                     |
| ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `Mist::Function::Start::Fn(<PreferredPort>)`               | Gate on `MistDNS`, bind UDP/TCP on loopback, build the catalog, spawn the server, return the bound port     |
| `Mist::Function::Port::Fn()`                               | The bound port, or `0` before start and without the `DNS` feature                                           |
| `Mist::Function::Enabled::Fn()`                            | Whether `MistDNS` enables the server                                                                        |
| `Mist::Function::DNSPort::Const`                           | Process-wide write-once bound port                                                                          |
| `Mist::Server::Build::Fn()`                                | Build the catalog with one `editor.land.` handler                                                           |
| `Mist::Server::Serve::Fn(<Catalog>, <Port>)`               | Async loopback bind-and-serve path                                                                          |
| `Mist::Zone::Authority::Fn()`                              | Build the `editor.land.` zone handler                                                                       |
| `Mist::Resolver::Loopback::ResolverLoopback::New(<Port>)`  | `reqwest` DNS override that short-circuits `*.editor.land` to `127.0.0.1`                                   |
| `Mist::Resolver::Land::Fn(<Port>)`                         | Build the `Resolver::Tokio` struct that queries `127.0.0.1:<Port>` over UDP with TCP fallback on truncation |
| `Mist::WebSocket::Serve::Fn(<Port>, <Secret>, <Registry>)` | Loopback WebSocket listener                                                                                 |
| `Mist::WebSocket::Client::WebSocketClient`                 | Client side: `Connect`, `ConnectWithSecret`, `invoke`, `notify`, `Reconnect`, `IsClosed`                    |

---

## Source Map 🗺️

| Path                                           | Role                                                                                                                         |
| ---------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`              | Crate root; module declarations and feature gates                                                                            |
| `Configuration/Source/Function.rs`             | Crate-root DNS entry points and the `DNSPort` cell                                                                           |
| `Configuration/Source/Function/`               | Crate-root DNS entry points (`Start`, `Port`, `Enabled`, `Enabled_Value`, `DNSPort`, `DeliverStartupReport`)                 |
| `Configuration/Source/Server.rs`               | Declares the `Build` and `Serve` child modules                                                                               |
| `Configuration/Source/Server/Build.rs`         | Catalog with one `editor.land.` handler                                                                                      |
| `Configuration/Source/Server/Serve.rs`         | Loopback UDP + TCP bind and serve                                                                                            |
| `Configuration/Source/Zone.rs`                 | Declares the `Authority`, `Custom`, `Handler`, and `Record` child modules                                                    |
| `Configuration/Source/Zone/Authority.rs`       | The `editor.land.` primary handler                                                                                           |
| `Configuration/Source/Zone/Custom.rs`          | A primary handler for an arbitrary origin                                                                                    |
| `Configuration/Source/Zone/Handler.rs`         | Load records, require an apex SOA, deny AXFR                                                                                 |
| `Configuration/Source/Zone/Record.rs`          | SOA, NS, and A records at TTL `300`                                                                                          |
| `Configuration/Source/ForwardSecurity.rs`      | Documentation-only refusal boundary                                                                                          |
| `Configuration/Source/Resolver.rs`             | Declares the `Loopback`, `Land`, and `Tokio` child modules                                                                   |
| `Configuration/Source/Resolver/Loopback.rs`    | `reqwest::dns::Resolve` short-circuit for `editor.land`                                                                      |
| `Configuration/Source/Resolver/Land.rs`        | Builds the `Resolver::Tokio` struct                                                                                          |
| `Configuration/Source/Resolver/Tokio.rs`       | Loopback DNS client: UDP retry, TCP fallback on TC, CNAME following, A/AAAA and typed records, TTL cache                     |
| `Configuration/Source/WebSocket.rs`            | `JSON-RPC` over `WebSocket`; declares the WebSocket child modules                                                            |
| `Configuration/Source/WebSocket/Serve.rs`      | Loopback WebSocket listener                                                                                                  |
| `Configuration/Source/WebSocket/Authorize.rs`  | Upgrade gate (header, query parameter, subprotocol)                                                                          |
| `Configuration/Source/WebSocket/Connection.rs` | One accepted connection: frames, batches, notifications                                                                      |
| `Configuration/Source/WebSocket/Registry.rs`   | Method dispatch table and optional fallback                                                                                  |
| `Configuration/Source/WebSocket/Client.rs`     | Client: connect, invoke, notify, reconnect                                                                                   |
| `Configuration/Source/WebSocket/Secret.rs`     | 32-byte per-spawn shared secret                                                                                              |
| `Configuration/Source/WebSocket/Timeout.rs`    | Per-request deadline (`LAND_MIST_WS_TIMEOUT_MS`, default `30 s`)                                                             |
| `Configuration/Source/WebSocket/Error.rs`      | Typed invoke failures                                                                                                        |
| `Configuration/Source/Assembly.rs`             | Composite assembly: materials `Zone`, `Resolver`, `WebSocket`, `ForwardSecurity`; requires `clock`, `socket`; provides `dns` |
| `Configuration/Source/Template.rs`             | Local `S!` lexemes                                                                                                           |
| `Configuration/Source/Boundary.rs`             | Product-plane boundary gate                                                                                                  |
| `Configuration/Build.rs`                       | Emits the package version and build identity                                                                                 |
| `Test/Integration.rs`                          | DNS integration suite (`DNS` feature)                                                                                        |
| `Test/Assembly.rs`, `Test/Boundary.rs`         | Assembly and boundary tests                                                                                                  |
| `Source/Template.rs`                           | Index-card template collected by `Maintain Template`                                                                         |
| `Documentation/GitHub/`                        | GitHub documentation: architecture, deep dive, and this index                                                                |
| `Documentation/Rust/`                          | Cargo doc output                                                                                                             |

---

## Boundaries 🚧

- **Library, not a process.** [`Mist`][Mist] 🌫️ has no binary target.
  [`Mountain`][Mountain] ⛰️ and [`Air`][Air] 🪁 link the crate;
  [`Grove`][Grove] 🌳 enables its `websocket` feature; [`Wind`][Wind] 🍃
  implements the browser client.
- **No forwarder.** The `ForwardSecurity` module holds no allowlist and no
  upstream forwarder. The DNS server refuses out-of-zone names at the catalog;
  `Resolver::Loopback` yields no address for out-of-zone names so `reqwest`
  falls through to system resolution.
- **Loopback only.** The DNS server checks the requested address, the bound UDP
  socket, and the bound TCP listener are loopback. The WebSocket listener binds
  `127.0.0.1:<Port>`.
- **WebSocket authentication.** `WebSocket::Serve::Fn` enforces the per-spawn
  shared secret when given `Secret:Some`; `Secret:None` accepts every loopback
  connection unchecked. [`Mountain`][Mountain] ⛰️ passes a generated secret and
  exposes it as `MountainWebSocketSecret`.
- **No DNSSEC.** The zone produces plain SOA, NS, and A rdata and no `RRSIG` or
  `DNSKEY` records. `Resolver::Tokio` neither sends the DO bit nor validates
  DNSSEC records or trust anchors. AXFR transfers are denied.
- **No wildcard.** The zone contains explicit names; a name inside
  `editor.land.` with no matching record is answered `NXDOMAIN`.
- **Feature gates.** Without `DNS`, no hickory dependency, server, or zone
  handler is compiled and `Function::Port::Fn()` returns `0`. Without
  `WebSocket`, the transport is not compiled.
- **Telemetry.** [`Mist`][Mist] 🌫️ emits `land:mist:server:start` per WebSocket
  server bind. Telemetry is OTLP-only and dev-opt-in; the event is a no-op in
  release or when capture is off.
- **No generated trees.** [`Mist`][Mist] 🌫️ has no generated source tree;
  `Target/` is Cargo build output and `Documentation/Rust/doc` is generated
  Cargo documentation output.
- **Not [`SideCar`][SideCar] 🚃.** [`SideCar`][SideCar] 🚃 is a separate Element
  that vendors `Node.js` runtimes; it does not depend on [`Mist`][Mist] 🌫️.

---

## Documentation 📚

- [Architecture][Architecture] - DNS zone, refusal boundary, WebSocket
  transport, and startup sequence
- [Deep Dive][DeepDive] - module details, data flow, wire protocol, integration
  points, configuration, and limits
- [Rust API Documentation](https://rust.documentation.mist.editor.land/)
- [Land Documentation][Land] - complete documentation index
- [RustInfrastructure][RustInfrastructure] - `Rust` backend components
- [Shim][Shim] - deep-shim interception system

---

## Related Elements 🔌

| Element                     | Relationship                                                                                         |
| --------------------------- | ---------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Starts the DNS server and the WebSocket server; stores the bound DNS port in `DNSPort` managed state |
| [**Air**][Air] 🪁           | Attaches `Mist::Resolver::Loopback` to secured HTTP clients under its `MistDNS` feature              |
| [**Grove**][Grove] 🌳       | Enables its `websocket` feature and connects through `Transport::Channel::MistTransport`             |
| [**Wind**][Wind] 🍃         | Carries the browser-side [`Mist`][Mist] 🌫️ WebSocket transport                                         |
| [**Sky**][Sky] 🌌           | Initializes the [`Mist`][Mist] 🌫️ WebSocket through [`Wind`][Wind] 🍃's bootstrap                      |
| [**SideCar**][SideCar] 🚃   | Separate Element; vendors `Node.js` runtimes and does not depend on [`Mist`][Mist] 🌫️                |

---

## Shim Compatibility 🛡️

| 🟠 Low-Level Shim                              | 🔵 Coverage Shim                   |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the Land deep-shim interception system. Gated behind
> `TierShim` env var (default: `None` - zero overhead). See the [Shim
> documentation][Shim].

**Shim Modules:** No shim-specific modules - events routed through
[`Wind`][Wind] 🍃/[`Mountain`][Mountain] ⛰️/[`Cocoon`][Cocoon] 🦋.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Mist) |
[Report an Issue](https://github.com/CodeEditorLand/Mist/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[Architecture]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/Architecture.md
[DeepDive]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/DeepDive.md
[AirArchitecture]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/Architecture.md
[MountainArchitecture]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[GroveArchitecture]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/Architecture.md
[WindArchitecture]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/Architecture.md
[RustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[Shim]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
