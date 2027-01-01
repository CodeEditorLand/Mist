# [`Mist`][Mist] 🌫️ - Deep Dive

[`Mist`][Mist] 🌫️ provides the DNS isolation and local WebSocket transport layer
within the Land ecosystem. [**Mist**][Mist] 🌫️ serves the authoritative
`editor.land` zone on loopback, refuses every out-of-zone name, and runs a local
`JSON-RPC` `WebSocket` transport for the direct workbench/backend path.

---

## Table of Contents 📑

1. [Architecture](#architecture)
2. [Key Modules](#key-modules)
3. [Data Flow](#data-flow)
4. [WebSocket Protocol](#websocket-protocol)
5. [Integration Points](#integration-points)
6. [Configuration](#configuration)
7. [Limits](#limits)

---

## Architecture 🏗️

[`Mist`][Mist] 🌫️ is a Rust library built on Hickory DNS. It exposes a public
API for starting the server, querying the bound port, and constructing
resolvers. The DNS catalog contains one zone: an authoritative `editor.land`
zone. There is no allowlist and no upstream forwarder.

`Configuration/Source/Library.rs` declares `Template`, `Assembly`, `Boundary`,
and `Function` always; the `DNS` feature adds `Server`, `Zone`, `Resolver`,
`ForwardSecurity`, and the test module, and the `WebSocket` feature adds the
`WebSocket` transport. Both features are off by default.

```mermaid
graph TB
    subgraph "Mist - DNS + WebSocket"
        LibRS["Configuration/Source/Library.rs\nPublic API and feature gates"]
        FunctionRS["Configuration/Source/Function.rs\nStart / Port / Enabled / DNSPort"]
        ServerRS["Configuration/Source/Server.rs\nHickory UDP + TCP listeners"]
        ZoneRS["Configuration/Source/Zone.rs\neditor.land zone authority"]
        ResolverRS["Configuration/Source/Resolver.rs\nreqwest DNS resolvers"]
        ForwardSecurity["Configuration/Source/ForwardSecurity.rs\nNo allowlist, no forwarder"]
        WebSocketRS["Configuration/Source/WebSocket.rs\nJSON-RPC over WebSocket"]
    end

    subgraph "DNS Catalog"
        AuthZone["editor.land. zone\nSOA / NS / A records"]
    end

    subgraph "Consumers"
        Mountain["Mountain\nstarts DNS + WebSocket"]
        Air["Air\nreqwest DNS override"]
        Grove["Grove\nMist WebSocket transport"]
        Wind["Wind\nMist WebSocket transport"]
    end

    LibRS --> FunctionRS
    FunctionRS --> ServerRS
    ServerRS --> ZoneRS
    ServerRS --> ForwardSecurity
    ZoneRS --> AuthZone
    LibRS --> ResolverRS
    LibRS --> WebSocketRS
    Mountain --> FunctionRS
    Mountain --> WebSocketRS
    Air --> ResolverRS
    Grove --> WebSocketRS
    Wind --> WebSocketRS
```

---

## Key Modules 🧩

| Path                                             | Description                                                                                                                                                            |
| :----------------------------------------------- | :--------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`                | Crate root: always declares `Template`, `Assembly`, `Boundary`, `Function`; `DNS` adds `Server`, `Zone`, `Resolver`, `ForwardSecurity`; `WebSocket` adds the transport |
| `Configuration/Source/Function/Start.rs`         | `Start::Fn(<PreferredPort>)`: gate on `MistDNS`, bind UDP/TCP on loopback, build the catalog, spawn the detached server, report the bound port                         |
| `Configuration/Source/Function/Port.rs`          | `Port::Fn() -> u16`: the bound port, or `0` before start and without `DNS`                                                                                             |
| `Configuration/Source/Function/Enabled.rs`       | `Enabled::Fn() -> bool`: reads `MistDNS` from the runtime environment, then the compile-time value                                                                     |
| `Configuration/Source/Function/Enabled_Value.rs` | `Enabled_Value::Fn`: accepts `Enabled`, `enabled`, `1`, `true`, `On`, `on`                                                                                             |
| `Configuration/Source/Function/DNSPort.rs`       | `DNSPort::Const`: write-once `OnceCell<u16>`                                                                                                                           |
| `Configuration/Source/Server/Build.rs`           | Builds a catalog with one `editor.land.` handler from `Zone::Authority::Fn`                                                                                            |
| `Configuration/Source/Server/Serve.rs`           | Binds loopback UDP + TCP, checks every socket is loopback, serves the catalog                                                                                          |
| `Configuration/Source/Zone/Authority.rs`         | Builds the `editor.land.` primary handler                                                                                                                              |
| `Configuration/Source/Zone/Custom.rs`            | Builds a primary handler for an arbitrary origin                                                                                                                       |
| `Configuration/Source/Zone/Handler.rs`           | Loads records into `InMemoryZoneHandler`, requires an apex SOA, denies AXFR                                                                                            |
| `Configuration/Source/Zone/Record.rs`            | Builds the SOA, NS and A records at TTL `300`                                                                                                                          |
| `Configuration/Source/ForwardSecurity.rs`        | Documentation-only forward boundary; no allowlist and no forwarder                                                                                                     |
| `Configuration/Source/Resolver/Loopback.rs`      | `reqwest::dns::Resolve`: `*.editor.land` -> `127.0.0.1`, out-of-zone yields no address                                                                                 |
| `Configuration/Source/Resolver/Land.rs`          | Builds the `Resolver::Tokio` struct for `127.0.0.1:<Port>`                                                                                                             |
| `Configuration/Source/Resolver/Tokio.rs`         | Loopback DNS client: UDP retry, TCP fallback on TC, CNAME following, A/AAAA and typed records, TTL cache, opt-in search/hosts                                          |
| `Configuration/Source/WebSocket/Serve.rs`        | Loopback WebSocket listener                                                                                                                                            |
| `Configuration/Source/WebSocket/Connection.rs`   | One accepted connection: upgrade, frame loop, batches, notifications                                                                                                   |
| `Configuration/Source/WebSocket/Authorize.rs`    | Upgrade gate: header, query parameter, or subprotocol                                                                                                                  |
| `Configuration/Source/WebSocket/Registry.rs`     | Method dispatch table and optional fallback                                                                                                                            |
| `Configuration/Source/WebSocket/Client.rs`       | Client: connect, invoke, notify, reconnect, pending map                                                                                                                |
| `Configuration/Source/WebSocket/Secret.rs`       | 32-byte per-spawn shared secret                                                                                                                                        |
| `Configuration/Source/WebSocket/Timeout.rs`      | Per-request deadline (`LAND_MIST_WS_TIMEOUT_MS`, default `30 s`)                                                                                                       |
| `Configuration/Source/WebSocket/Error.rs`        | Typed invoke failures                                                                                                                                                  |
| `Test/Integration.rs`                            | DNS integration suite: zone records, catalog boundary, loopback binding, resolvers, startup                                                                            |

---

## Data Flow 🔄

```mermaid
sequenceDiagram
    participant App as Application
    participant Tokio as Resolver::Tokio
    participant MistServer as Mist DNS Server
    participant Catalog as Server::Build catalog

    App->>Tokio: resolve("www.editor.land")
    Tokio->>MistServer: A then AAAA query over UDP 127.0.0.1:Port
    MistServer->>Catalog: lookup www.editor.land.
    Catalog->>MistServer: A record 127.0.0.1
    MistServer->>Tokio: NoError response
    Tokio->>App: 127.0.0.1

    App->>Tokio: resolve("external.example.com")
    Tokio->>MistServer: A query over UDP
    MistServer->>Catalog: lookup external.example.com.
    Catalog->>MistServer: no zone handler -> REFUSED
    MistServer->>Tokio: REFUSED response
    Tokio->>App: empty address list
```

**Resolver::Loopback** is the `reqwest` DNS override. It answers `editor.land`
and any name ending in `.editor.land` with the constant `127.0.0.1:0` and
consults no server. For any other name it yields an empty iterator, so `reqwest`
falls through to system resolution. The port passed to
`Loopback::ResolverLoopback::New` is reserved and unused.

**Resolver::Tokio** (built by `Resolver::Land::Fn(<Port>)`) queries
`127.0.0.1:<Port>` over UDP with one retry after a timeout. When a reply carries
the TC bit it repeats the question over DNS-over-TCP on the same loopback port.
It parses replies with `hickory-proto`, follows CNAME chains within and across
replies (bounded by `MaxCnameHops::Const`, with loop rejection), and returns the
`A`/`AAAA` answers as `SocketAddr`s with port `0`. A `NoError` reply yields its
addresses, `NXDomain` and `Refused` yield an empty list, and any other response
code or transport/protocol failure returns an error. `ResolveRecords` returns a
requested record type (`A`, `AAAA`, `CNAME`, `NS`, `SOA`, `MX`, `TXT`, ...;
`ANY` returns every answer owned by the name). Positive address answers are
cached per resolver instance for the minimum answer TTL (at most `256` entries;
TTL `0` is not cached; negatives are not cached). `WithSearchDomains` opts in to
search suffix expansion and `WithHosts` opts in to `/etc/hosts`-style entries;
neither reads system configuration implicitly. It does not validate DNSSEC: no
DO bit is sent, no `RRSIG`/`DNSKEY`/`DS` records or trust anchors are checked,
and the `AD` flag is never trusted.

**DNS startup sequence:**

1. [`Mountain`][Mountain] ⛰️ checks `Mist::Function::Enabled_Value::Fn` against
   `MistDNS`.
2. When enabled, [`Mountain`][Mountain] ⛰️ calls
   `Mist::Function::Start::Fn(5380)` in a blocking task, falling back to
   `Start::Fn(0)` on error.
3. `Start::Fn` binds UDP on `127.0.0.1:<preferred>` (or an OS-assigned ephemeral
   port), reads the bound port, binds TCP on the same port, builds the catalog
   with `Server::Build::Fn`, registers both sockets on a Hickory `Server`, and
   reports the bound port over an `mpsc` channel.
4. `Start::Fn` sets `Function::DNSPort::Const` and returns the real bound port;
   [`Mountain`][Mountain] ⛰️ stores the port in its `DNSPort` managed state.
5. `Server::Serve::Fn` is the async bind-and-serve path used by tests and
   embedders. It checks the requested address, the bound UDP socket, and the
   bound TCP listener are loopback, registers both sockets, and awaits
   `block_until_done`.

**WebSocket request flow:**

1. A client connects to `ws://127.0.0.1:<Port>` with the shared secret.
2. `WebSocket::Authorize::Fn` accepts the upgrade; `Connection::Fn` reads
   frames.
3. A text frame `{id, method, params}` is dispatched through `Registry::Lookup`,
   then `Registry::LookupDefault`, and otherwise answered with an
   `Unknown method` error.
4. The handler result becomes `{id, result}` or `{id, error}`. A notification
   (`id: null`) runs the handler and sends nothing.
5. `Client::WebSocketClient::invoke` settles the pending entry, or returns a
   typed `Timeout`, `Cancelled`, `ConnectionClosed`, or `SendFailed` error.

---

## WebSocket Protocol 📨

### Envelope ✉️

| Frame                                        | Meaning                                                                |
| -------------------------------------------- | ---------------------------------------------------------------------- |
| `{"id": 1, "method": "m", "params": []}`     | Request; the reply carries the same `id`                               |
| `{"id": 1, "result": ...}`                   | Success reply                                                          |
| `{"id": 1, "error": "..."}`                  | Handler error reply                                                    |
| `{"id": null, "method": "m", "params": ...}` | Notification; the handler runs and no reply is sent                    |
| `[ ... ]`                                    | JSON-RPC 2.0 batch; non-notification replies are returned as one array |

A batch of notifications alone sends nothing. An empty array answers one
`{"error": {"code": -32600, "message": "Invalid Request"}, "id": null}`. A
non-object element in a batch answers one `Invalid Request` of its own. Batch
entries run sequentially in frame order, and a malformed element does not stop
the remaining entries. A single envelope is handled unchanged. Binary frames are
logged at trace and ignored.

### Upgrade Authentication 🔐

| Form        | Client presents                    | Server behavior                                    |
| ----------- | ---------------------------------- | -------------------------------------------------- |
| Header      | `X-Land-Secret: <64-hex>`          | Accepted when the constant-time comparison matches |
| Query       | `?secret=<64-hex>`                 | Accepted when the constant-time comparison matches |
| Subprotocol | `Sec-WebSocket-Protocol: <64-hex>` | Accepted and echoed as `Sec-WebSocket-Protocol`    |
| None        | No valid form                      | `403 Forbidden` before any message is read         |

`WebSocket::Secret::WebSocketSecret` is 32 random bytes from `rand::random`.
`AsHex` produces 64 lowercase hex characters; `FromHex` parses 64 hex characters
and rejects any other length. `WebSocket::Credential::Fn` always runs over the
full expected length and folds a length mismatch into the same accumulator, so
the comparison does not return early on the first differing byte.

`Secret:Some` enforces the upgrade gate. `Secret:None` accepts every loopback
connection unchecked; callers that expose the listener beyond a trusted peer
should pass a secret.

### Registry and Handlers 🧰

`WebSocket::Registry::WebSocketRegistry` is a concurrent
`BBTreeMap<String, Handler::WebSocketHandlerType>` plus an optional fallback.
`Register` inserts a handler for one method name and replaces an earlier handler
with the same name. `RegisterDefault` sets the fallback invoked for a method
with no registration; the fallback receives the method name alongside the
params. `New` installs no fallback, so an unregistered method answers
`{"error": "Unknown method: <Method>", "id": <id>}`.

### Client Surface 🧭

| Method                                   | Behavior                                                                               |
| ---------------------------------------- | -------------------------------------------------------------------------------------- |
| `Connect(<Address>)`                     | Dials `Address` and spawns the reader task; no secret header                           |
| `ConnectWithSecret(<Address>, <Secret>)` | Dials with `X-Land-Secret` on the upgrade and spawns the reader task                   |
| `invoke(<Method>, <Params>)`             | Sends `{id, method, params}` with a fresh id and waits for the reply or the deadline   |
| `notify(<Method>, <Params>)`             | Sends `{id: null, method, params}`; no response expected                               |
| `Reconnect()`                            | Re-dials the stored address (re-sending `X-Land-Secret` when used); refuses while open |
| `IsClosed()`                             | Reports the closed flag                                                                |

Each `invoke` has a deadline from `WebSocket::Timeout::Fn`. The default is
`30 s`; `LAND_MIST_WS_TIMEOUT_MS` overrides it in milliseconds. A zero value
falls back to one second with a warning, and a missing or unparsable value uses
the default. `invoke` returns
`Error::WebSocketErrorEnum::Timeout { Method, Identifier, Millis }`,
`Cancelled`, `ConnectionClosed`, or `SendFailed` as a string. A timed-out
request may still run on the peer; a late reply is warned about and dropped.
Reconnect is explicit; [`Mist`][Mist] 🌫️ has no automatic retry or backoff. The
reader task ignores malformed frames and frames whose `id` is not a number.

---

## Integration Points 🔌

| Connecting Element          | Direction         | Mechanism                                                                        | Description                                                                                                                                                                                                                                                                                                                                 |
| :-------------------------- | :---------------- | :------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [**Mountain**][Mountain] ⛰️ | Consumer          | `Mist::Function::Start::Fn(5380)` / `Mist::WebSocket::Serve::Fn`                 | Starts the DNS server in a blocking task with a `Start::Fn(0)` fallback; stores the bound port in `DNSPort` managed state; starts the WebSocket server on `127.0.0.1:5051` when `TierWebSocket=Mist`, exposes `MountainWebSocketSecret` and `MountainWebSocketPort`, and registers a fallback that bridges methods into `MountainIPCInvoke` |
| [**Air**][Air] 🪁           | Consumer          | `Mist::Resolver::Loopback` under its `MistDNS` feature                           | `SecuredClientBuilder` attaches `Mist::Resolver::Loopback::ResolverLoopback::New(<DNSPort>)` when `Mist::Function::Enabled::Fn()` holds; `HTTP::DNSPort()` reads `Mist::Function::Port::Fn()`                                                                                                                                               |
| [**Grove**][Grove] 🌳       | Consumer          | [`Mist`][Mist] 🌫️'s `WebSocket` feature ([`Grove`][Grove]'s `websocket` feature) | `Transport::Channel::MistTransport` dials `ws://127.0.0.1:<port>` with the secret from `MountainWebSocketSecret` when present, reconnects with 100/200/400/1000/2000 ms backoff, and retries the invoke or notify once                                                                                                                      |
| [**Wind**][Wind] 🍃         | Consumer          | [`Wind`][Wind]'s [`Mist`][Mist] 🌫️ WebSocket transport module                    | Browser-side direct transport; `Initialize(port, secret)` sets the target, `invoke` has a per-call deadline (default `5000 ms`, ceiling `15000 ms`), and reconnect uses backoff; `TauriMainProcessService` delegates to it                                                                                                                  |
| [**Sky**][Sky] 🌌           | Indirect consumer | [`Wind`][Wind] 🍃 transport                                                      | Initializes the [`Mist`][Mist] 🌫️ WebSocket through [`Wind`][Wind]'s bootstrap                                                                                                                                                                                                                                                              |
| [**SideCar**][SideCar] 🚃   | Not a consumer    | Separate Element                                                                 | Vendors `Node.js` runtimes; it does not depend on [`Mist`][Mist] 🌫️                                                                                                                                                                                                                                                                         |

[`Mist`][Mist] 🌫️ is a library, not a binary. [`Mountain`][Mountain] ⛰️ and
[`Air`][Air] 🪁 link the crate directly; [`Grove`][Grove] 🌳 enables its
`websocket` feature; [`Wind`][Wind] 🍃 implements its own client over the wire
protocol. [`SideCar`][SideCar] 🚃 is a separate Element and is not a DNS
consumer.

---

## Configuration ⚙️

| Parameter                 | Value                                     | Description                                                                                |
| :------------------------ | :---------------------------------------- | :----------------------------------------------------------------------------------------- |
| Preferred port            | `5380`                                    | Primary bind port; a busy or zero value falls back to an OS-assigned ephemeral port        |
| Bind address              | `127.0.0.1`                               | Loopback only; the requested address, bound UDP socket, and bound TCP listener are checked |
| Authoritative zone        | `editor.land.`                            | One zone handler; no wildcard record                                                       |
| Zone records              | SOA, NS, A at TTL `300`                   | `Zone::Record::Fn` literals; every A record is a loopback address                          |
| Forward allowlist         | None                                      | There is no allowlist to configure                                                         |
| Upstream forwarder        | None                                      | Out-of-zone names are refused                                                              |
| DNSSEC                    | None                                      | Plain rdata; no `RRSIG` or `DNSKEY`                                                        |
| AXFR                      | Denied                                    | `AxfrPolicy::Deny` on the zone handler                                                     |
| `DNS` feature             | Off by default                            | Compiles `Server`, `Zone`, `Resolver`, `ForwardSecurity`                                   |
| `WebSocket` feature       | Off by default                            | Compiles the `JSON-RPC` transport                                                          |
| DNS runtime gate          | `MistDNS=Enabled` (`1`, `true`, `On`)     | `Function::Start::Fn` refuses unless enabled                                               |
| WebSocket bind            | `127.0.0.1:<Port>`                        | The embedder chooses the port; [`Mountain`][Mountain] ⛰️ uses `5051`                       |
| WebSocket secret          | 32 bytes, 64 hex characters               | Per-spawn shared secret; optional at `Serve::Fn`                                           |
| WebSocket request timeout | `LAND_MIST_WS_TIMEOUT_MS`, default `30 s` | Zero falls back to one second with a warning                                               |
| Resolver timeout          | `2 s`                                     | Fixed per UDP attempt and per TCP phase in `Resolver::Tokio`; one UDP retry, TCP on TC     |
| Loopback resolver         | `*.editor.land` -> `127.0.0.1`            | Out-of-zone names yield no address so `reqwest` falls through to system resolution         |

[`Mist`][Mist] 🌫️ emits one `land:mist:server:start` telemetry event per
WebSocket server bind. Telemetry is OTLP-only and dev-opt-in; the event is a
no-op in release or when capture is off.

---

## Limits ⚠️

- Without the `DNS` feature no DNS server, hickory dependency, or zone handler
  is compiled; `Function::Port::Fn()` returns `0`.
- `Function::DNSPort::Const` is process-wide and write-once; the detached server
  has no shutdown handle and ends only with the process.
- The preferred port is a request, not a guarantee: the OS may assign another
  port, and the returned value is the bound one.
- `Server::Serve::Fn` has no shutdown handle and returns only when
  `block_until_done` ends or fails.
- `WebSocket::Serve::Fn` never returns while serving and has no shutdown path.
- The zone is fixed: names and addresses are literals in `Zone::Record::Fn`, not
  parameters. There is no wildcard record.
- `Zone::Custom::Fn` inserts records as supplied and applies no loopback filter
  to addresses.
- `Resolver::Tokio` queries only `127.0.0.1:<Port>` over UDP/TCP: no upstream or
  system-resolver fallback, no EDNS0/OPT, no DNS-over-TLS/HTTPS, and no DNSSEC
  validation (no DO bit, no `RRSIG`/`DNSKEY`/`DS` checks, no trust anchors). Its
  cache holds positive `ResolveName` answers only, with no negative caching or
  TTL refresh. Search domains and hosts entries are opt-in and default empty; no
  system hosts or resolver configuration file is read.
- `Resolver::Loopback` answers with the constant `127.0.0.1:0`; no server is
  consulted and the port plays no part in the result.
- The `ForwardSecurity` module is documentation-only; the boundary is enforced
  by `Server::Build`, `Server::Serve`, and `Resolver::Loopback`.
- `WebSocket` binary frames are ignored; reconnect is explicit on the client; a
  timed-out request may still run on the peer.
- [`Mist`][Mist] 🌫️ has no binary target; it is a library embedded by its
  consumers.
- Telemetry capture is a no-op in release builds or when capture is off.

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
