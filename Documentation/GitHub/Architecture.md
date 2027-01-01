<table>
	<tr>
		<td colspan="1">
			<h3 align="center">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://editor.land/Dark/Image/GitHub/Land.svg" />
					<source media="(prefers-color-scheme: light)" srcset="https://editor.land/Image/GitHub/Land.svg" />
					<img width="28" alt="Land Logo" src="https://editor.land/Image/GitHub/Land.svg" />
				</picture>
			</h3>
		</td>
		<td colspan="3" valign="top">
			<h3 align="center">
				Mist&#x2001;🌫️
			</h3>
		</td>
	</tr>
</table>

---

# [**Mist**][Mist] 🌫️ Architecture

[`Mist`][Mist] 🌫️ is the local DNS and WebSocket transport Element for
[`Land`][Land] 🏞️'s private network:

- Serves the authoritative `editor.land` zone on loopback (preferred port
  `5380`, UDP + TCP)
- Refuses every name outside `editor.land.`; there is no allowlist and no
  forwarder
- Runs a local `JSON-RPC` `WebSocket` transport for the direct workbench/backend
  path
- Short-circuits `*.editor.land` to `127.0.0.1` for `reqwest` DNS overrides

The `DNS` and `WebSocket` Cargo features are both off by default. Starting the
DNS server also requires `MistDNS=Enabled` in the runtime environment.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [DNS Zone Configuration](#dns-zone-configuration)
4. [Refusal Boundary](#refusal-boundary)
5. [WebSocket Transport](#websocket-transport)
6. [Startup Sequence](#startup-sequence)
7. [Related Documentation](#related-documentation)
8. [Shim Compatibility](#shim-compatibility)

---

```mermaid
graph TB
    subgraph Mist["Mist - Local DNS + WebSocket Server"]
        START["Function::Start::Fn<br/>preferred port 5380<br/>loopback UDP + TCP"]
        BUILD["Server::Build::Fn<br/>one editor.land. handler"]
        ZONE["Zone::Record::Fn<br/>SOA / NS / A records"]
        SERVE["Server::Serve::Fn<br/>loopback-only bind"]
        REFUSE["ForwardSecurity<br/>no allowlist, no forwarder"]
        LOOP["Resolver::Loopback<br/>*.editor.land -> 127.0.0.1"]
        TOKIO["Resolver::Tokio<br/>UDP + TCP fallback to 127.0.0.1:Port"]
        WS["WebSocket::Serve::Fn<br/>JSON-RPC over WebSocket"]

        START --> BUILD
        BUILD --> ZONE
        BUILD --> SERVE
        SERVE --> REFUSE
    end

    DNS_CLIENTS["Mountain / Air / Grove"] -->|"DNS queries"| SERVE
    WS_CLIENTS["Mountain / Wind / Grove"] -->|"JSON-RPC"| WS
    AIR["Air"] -->|"reqwest DNS override"| LOOP
    OUT["Names outside editor.land."] -->|"REFUSED"| REFUSE
```

## Overview 📋

[`Mist`][Mist] 🌫️ is a `Rust` library that runs a local `Hickory DNS` server
authoritative for the `editor.land` zone on loopback, and a local `JSON-RPC`
`WebSocket` transport. The DNS server is opt-in and test-focused; the
`WebSocket` transport is opt-in through its own feature.

| Attribute        | Value                                                                                                                                                               |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language         | `Rust` (edition 2024)                                                                                                                                               |
| Crate type       | Library (no binary target)                                                                                                                                          |
| DNS library      | `hickory-server`, `hickory-proto` (optional, `DNS` feature)                                                                                                         |
| Preferred port   | `5380` (UDP + TCP); falls back to an OS-assigned ephemeral port                                                                                                     |
| Features         | `DNS`, `WebSocket` (both off by default)                                                                                                                            |
| Workspace crates | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Compositional`, `Lexeme`                                                                                                       |
| Optional crates  | `anyhow`, `bbtree`, `futures-util`, `hex`, `hickory-proto`, `hickory-server`, `once_cell`, `rand`, `reqwest`, `serde_json`, `tokio`, `tokio-tungstenite`, `tracing` |
| Consumed by      | [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, [`Grove`][Grove] 🌳, [`Wind`][Wind] 🍃 (and [`Sky`][Sky] 🌌 through [`Wind`][Wind])                                     |
| Runtime gate     | `MistDNS=Enabled` (also `1`, `true`, `On`) for `Function::Start::Fn`                                                                                                |

- [`Mist`][Mist] 🌫️ provides DNS isolation for the private `editor.land` network
  and the local WebSocket transport used by [`Mountain`][Mountain] ⛰️,
  [`Air`][Air] 🪁, [`Grove`][Grove] 🌳, and [`Wind`][Wind] 🍃.
- [`Mist`][Mist] 🌫️ is a separate Element from [`SideCar`][SideCar] 🚃:
  [`SideCar`][SideCar] 🚃 vendors `Node.js` and does not depend on
  [`Mist`][Mist] 🌫️.
- There is no allowlist and no upstream forwarder. Every name outside
  `editor.land.` is refused.

---

## Architecture 🏗️

`Configuration/Source/Library.rs` declares `Template`, `Assembly`, `Boundary`,
and `Function` always. The `DNS` feature adds `Server`, `Zone`, `Resolver`,
`ForwardSecurity`, and the `#[cfg(test)]` `Test` module. The `WebSocket` feature
adds the `WebSocket` transport. Without either feature, only `Template`,
`Assembly`, `Boundary`, and `Function` (`Port::Fn`) are compiled.

```text
+------------------------------------------------------------------------+
|                                Mist                                    |
|                                                                        |
|  Function::Start::Fn / Port::Fn / Enabled::Fn / DNSPort::Const         |
|      |                                                                 |
|      +--> Server::Build::Fn --> Zone::Authority::Fn --> Zone::Record   |
|      |                              |                                  |
|      +--> Server::Serve::Fn <-------+   (loopback UDP + TCP)           |
|                                                                        |
|  ForwardSecurity: no allowlist, no forwarder (documentation boundary)  |
|  Resolver::Loopback / Resolver::Land -> Resolver::Tokio                |
|  WebSocket::Serve::Fn -> Connection -> Registry (JSON-RPC)             |
+------------------------------------------------------------------------+
```

### Module Map 🗺️

| Path                                                    | Purpose                                                                                 |
| ------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`                       | Crate root; module declarations and feature gates                                       |
| `Configuration/Source/Function.rs`                      | Crate-root DNS entry points and the process-wide `DNSPort` cell                         |
| `Configuration/Source/Function/Start.rs`                | `Start::Fn`: gate, bind UDP/TCP, build the catalog, report the bound port               |
| `Configuration/Source/Function/Port.rs`                 | `Port::Fn`: the bound port, or `0` before start and without `DNS`                       |
| `Configuration/Source/Function/Enabled.rs`              | `Enabled::Fn`: read `MistDNS` from the runtime environment, then the compile-time value |
| `Configuration/Source/Function/Enabled_Value.rs`        | `Enabled_Value::Fn`: parse `Enabled`, `enabled`, `1`, `true`, `On`, `on`                |
| `Configuration/Source/Function/DNSPort.rs`              | `DNSPort::Const`: write-once `OnceCell<u16>`                                            |
| `Configuration/Source/Function/DeliverStartupReport.rs` | Deliver the bound port or error to `Start::Fn`                                          |
| `Configuration/Source/Server.rs`                        | Declares `Build` and `Serve`                                                            |
| `Configuration/Source/Server/Build.rs`                  | Builds the catalog with one `editor.land.` handler                                      |
| `Configuration/Source/Server/Serve.rs`                  | Binds loopback UDP + TCP and serves the catalog                                         |
| `Configuration/Source/Server/Serve/Const.rs`            | TCP response buffer capacity (`65_535`)                                                 |
| `Configuration/Source/Zone.rs`                          | Declares `Authority`, `Custom`, `Handler`, `Record`                                     |
| `Configuration/Source/Zone/Authority.rs`                | Builds the `editor.land.` primary handler                                               |
| `Configuration/Source/Zone/Custom.rs`                   | Builds a primary handler for an arbitrary origin                                        |
| `Configuration/Source/Zone/Handler.rs`                  | Loads records into an `InMemoryZoneHandler`; denies AXFR                                |
| `Configuration/Source/Zone/Record.rs`                   | Builds the SOA, NS and A records                                                        |
| `Configuration/Source/ForwardSecurity.rs`               | Documentation-only forward boundary                                                     |
| `Configuration/Source/Resolver.rs`                      | Declares `Land`, `Loopback`, `Tokio`                                                    |
| `Configuration/Source/Resolver/Loopback.rs`             | `reqwest::dns::Resolve` short-circuit for `editor.land`                                 |
| `Configuration/Source/Resolver/Land.rs`                 | Builds the `Resolver::Tokio` struct                                                     |
| `Configuration/Source/Resolver/Tokio.rs`                | Loopback DNS client: UDP retry, TCP fallback, CNAME, typed records, TTL cache           |
| `Configuration/Source/WebSocket.rs`                     | `JSON-RPC` over `WebSocket`; declares the WebSocket child modules                       |
| `Configuration/Source/WebSocket/Serve.rs`               | Loopback WebSocket listener                                                             |
| `Configuration/Source/WebSocket/Authorize.rs`           | Upgrade gate (header, query parameter, subprotocol)                                     |
| `Configuration/Source/WebSocket/Connection.rs`          | One accepted connection; dispatch, batches, notifications                               |
| `Configuration/Source/WebSocket/Registry.rs`            | Method dispatch table and optional fallback                                             |
| `Configuration/Source/WebSocket/Client.rs`              | Client side: connect, invoke, notify, reconnect                                         |
| `Configuration/Source/WebSocket/Secret.rs`              | 32-byte per-spawn shared secret                                                         |
| `Configuration/Source/WebSocket/Timeout.rs`             | Per-request deadline                                                                    |
| `Configuration/Source/WebSocket/Error.rs`               | Typed invoke failures                                                                   |
| `Configuration/Source/Assembly.rs`                      | `Composite` assembly declaration                                                        |
| `Configuration/Source/Template.rs`                      | Local `S!` lexemes                                                                      |
| `Configuration/Source/Boundary.rs`                      | Product-plane boundary gate                                                             |
| `Configuration/Build.rs`                                | Emits the package version and build identity                                            |
| `Test/Integration.rs`                                   | DNS integration suite (`DNS` feature)                                                   |
| `Test/Assembly.rs`                                      | Assembly contract test                                                                  |
| `Test/Boundary.rs`                                      | Boundary gate tests                                                                     |
| `Source/Template.rs`                                    | Index-card template collected by `Maintain Template`                                    |

---

## DNS Zone Configuration 🌐

`Zone::Record::Fn` builds the records for `editor.land.` at TTL `300`. The zone
is fixed: names and addresses are literals in that module.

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

The zone has no wildcard record. The A records are loopback addresses; the
subdomain addresses are assigned by index, so every served name resolves to a
loopback address.

### Resolution Rules 📋

| Query Pattern                   | Response   | Behavior                                        |
| ------------------------------- | ---------- | ----------------------------------------------- |
| A name present in the zone      | `A` record | Authoritative answer from the zone              |
| Another `*.editor.land` name    | `NXDOMAIN` | The authoritative zone has no matching record   |
| Any name outside `editor.land.` | `REFUSED`  | No zone handler is registered for the name      |
| Any forwarded name              | None       | There is no allowlist and no upstream forwarder |

`Zone::Authority::Fn` builds the handler with `AxfrPolicy::Deny`, so AXFR
transfers are refused. The zone has no DNSSEC signing: `Zone::Record::Fn`
produces plain SOA, NS and A rdata and no `RRSIG` or `DNSKEY` records.
`Resolver::Tokio` likewise performs no DNSSEC validation: it sends no DO bit and
checks no `RRSIG`/`DNSKEY`/`DS` records or trust anchors.

`Zone::Custom::Fn` builds a primary handler for an arbitrary origin from a
supplied record list. It refuses a record set with no SOA for the origin, a
record whose name is outside the origin, and a SOA that is not at the apex. It
does not apply a loopback filter to supplied addresses.

---

## Refusal Boundary 🚫

[`Mist`][Mist] 🌫️ has no forward allowlist and no upstream forwarder.
`Server::Build::Fn` upserts exactly one zone handler for `editor.land.`;
`Catalog::lookup` answers `REFUSED` for every name with no matching handler. The
`ForwardSecurity` module is the documentation boundary: it holds no forwarder
and no allowlist, and the boundary is enforced by `Server::Build`,
`Server::Serve`, and `Resolver::Loopback`.

The boundary has two halves:

- The DNS server refuses out-of-zone names at the catalog.
- `Resolver::Loopback` short-circuits `editor.land` and `*.editor.land` names to
  `127.0.0.1` and yields no address for any other name. `reqwest` therefore
  falls through to system resolution for out-of-zone names; the resolver does
  not forward them through [`Mist`][Mist] 🌫️.

`Test/Integration/NoForwardAllowlistClaim.rs` pins the refusal claim:
`Configuration/Source/ForwardSecurity.rs` must contain `REFUSED` and must not
claim a `DefaultForwardAllowlist` or an upstream forwarder.
`Test/Integration/NonEditorLandNamesAreRefused.rs` and
`Test/Integration/DNSCatalogBuilding.rs` exercise the catalog boundary.

---

## WebSocket Transport 🔌

In addition to DNS serving, [`Mist`][Mist] 🌫️ provides a local `JSON-RPC`
`WebSocket` transport for the direct workbench/backend path.
[`Mountain`][Mountain] ⛰️ runs the server and [`Wind`][Wind] 🍃 /
[`Grove`][Grove] 🌳 are clients.

`WebSocket::Serve::Fn(<Port>, <Secret>, <Registry>)` binds `127.0.0.1:<Port>`,
emits one `land:mist:server:start` telemetry event, and accepts connections in a
loop; each connection runs in its own task. `Secret:Some` enforces upgrade-time
authentication; `Secret:None` accepts every loopback connection unchecked.
`Serve::Fn` returns only on a bind failure and has no shutdown path. Telemetry
is OTLP-only and dev-opt-in; the event is a no-op in release or when capture is
off.

### Upgrade Authentication 🔐

| Form        | How the client presents the secret |
| ----------- | ---------------------------------- |
| Header      | `X-Land-Secret: <64-hex>`          |
| Query       | `?secret=<64-hex>`                 |
| Subprotocol | `Sec-WebSocket-Protocol: <64-hex>` |

A missing or mismatched secret is rejected with `403 Forbidden` before any
message is read. The comparison is constant-time (`WebSocket::Credential::Fn`).
When the subprotocol matched, the server echoes `Sec-WebSocket-Protocol: <hex>`.
Browsers use the subprotocol form because they cannot set upgrade headers.

`WebSocket::Secret::WebSocketSecret` is 32 random bytes, hex-encoded as 64
lowercase characters; `FromHex` rejects any other length.

### Wire Protocol 📨

- Every text frame is a JSON envelope: `{id, method, params}` for a request and
  `{id, result}` or `{id, error}` for a reply.
- A null `id` is a notification: the handler runs and no frame is sent back.
- A text frame that is a JSON array is a JSON-RPC 2.0 batch. Non-notification
  replies are sent back as one JSON array; an all-notification batch sends
  nothing; an empty array answers one `Invalid Request` (`-32600`).
- Binary frames are logged and ignored.
- `WebSocket::Registry::WebSocketRegistry` maps method names to handlers and
  holds an optional fallback. An unregistered method with no fallback answers
  `{"error": "Unknown method: <Method>", "id": <id>}`.

### Client Surface 🧭

`WebSocket::Client::WebSocketClient` is the client side: `Connect` dials without
a secret, `ConnectWithSecret` dials with `X-Land-Secret`, `Reconnect` re-dials
the stored address explicitly, `invoke` sends a request and awaits its reply,
`notify` sends a one-way notification, and `IsClosed` reports the closed flag.
Each `invoke` has a deadline from `WebSocket::Timeout::Fn`: the default is
`30 s`, overridable with `LAND_MIST_WS_TIMEOUT_MS`; a zero value falls back to
one second with a warning. `invoke` reports `Timeout`, `Cancelled`,
`ConnectionClosed`, and `SendFailed` as typed errors flattened to strings at the
transport boundary. Reconnect is explicit; there is no automatic retry or
backoff in [`Mist`][Mist] 🌫️.

[`Mountain`][Mountain] ⛰️ starts the server on `127.0.0.1:5051` when
`TierWebSocket=Mist` and registers a fallback handler that bridges every method
into `MountainIPCInvoke`. [`Grove`][Grove] 🌳 enables the `websocket` feature
and connects through `Transport::Channel::MistTransport`; [`Wind`][Wind] 🍃
carries the browser-side [`Mist`][Mist] 🌫️ WebSocket transport.

---

## Startup Sequence 🚀

```mermaid
sequenceDiagram
    participant Host as Mountain or embedder
    participant Start as Function::Start::Fn
    participant Gate as Function::Enabled::Fn
    participant Server as Server::Build::Fn / Hickory
    participant Port as Function::DNSPort::Const

    Host->>Start: Start::Fn(5380)
    Start->>Gate: check MistDNS
    Gate-->>Start: enabled
    Start->>Start: refuse if DNSPort already set
    Start->>Server: bind UDP 127.0.0.1:Port (ephemeral fallback)
    Start->>Server: bind TCP on the same port
    Start->>Server: build catalog (one editor.land. handler)
    Server-->>Start: report bound port over mpsc
    Start->>Port: set(bound port)
    Start-->>Host: Ok(bound port)
```

1. [`Mountain`][Mountain] ⛰️ checks `Mist::Function::Enabled_Value::Fn` against
   `MistDNS`. When enabled, it calls `Mist::Function::Start::Fn(5380)` and falls
   back to `Start::Fn(0)` on error; the returned port is stored in
   [`Mountain`][Mountain] ⛰️'s `DNSPort` managed state.
2. `Function::Start::Fn` refuses unless `Function::Enabled::Fn` holds, and
   refuses a second start because `Function::DNSPort::Const` is write-once.
3. The detached server thread binds UDP on `127.0.0.1:<preferred>`; a busy or
   zero preferred port falls back to an OS-assigned ephemeral port. It reads the
   bound port, binds TCP on the same port, builds the catalog with
   `Server::Build::Fn`, registers both sockets on a Hickory `Server`, and only
   then reports the bound port over an `mpsc` channel.
4. `Function::Start::Fn` blocks on the report, sets `Function::DNSPort::Const`
   and returns the real bound port. `Function::Port::Fn()` reads the same value
   and returns `0` before start (and always `0` without the `DNS` feature).
5. `Server::Serve::Fn(<Catalog>, <Port>)` is the async bind-and-serve path used
   by tests and embedders. It checks the requested address, the bound UDP
   socket, and the bound TCP listener are loopback, registers both sockets, and
   awaits `block_until_done`. It has no shutdown handle and returns only when
   the server ends.

`WebSocket::Serve::Fn` is started separately by its embedder
([`Mountain`][Mountain] ⛰️ starts it on `127.0.0.1:5051` when
`TierWebSocket=Mist`). It is independent of the DNS `Start::Fn` path.

---

## Related Documentation 📚

- [Air][AirArchitecture] 🪁 - background daemon; attaches
  `Mist::Resolver::Loopback` to secured HTTP clients under its `MistDNS` feature
- [Mountain][MountainArchitecture] ⛰️ - main backend; starts the DNS server and
  the WebSocket server
- [Grove][GroveArchitecture] 🌳 - transport layer; its `websocket` feature
  compiles `Mist::WebSocket`
- [Wind][WindArchitecture] 🍃 - browser bridge; its [`Mist`][Mist] 🌫️ WebSocket
  transport is the direct client
- [RustInfrastructure][RustInfrastructure] - `Rust` backend components
- [Shim][Shim] - deep-shim interception system

---

## Shim Compatibility 🛡️

| 🟠 Low-Level Shim                              | 🔵 Coverage Shim                   |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the Land deep-shim interception system. The shim
> intercepts VS Code engine events at both the JavaScript prototype level (🟠
> orange) and the application service level (🔵 blue). Gated behind `TierShim`
> env var (default: `None` - zero overhead). See the [Shim documentation][Shim].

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
