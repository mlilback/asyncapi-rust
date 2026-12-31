# asyncapi-rust

[![Crates.io](https://img.shields.io/crates/v/asyncapi-rust.svg)](https://crates.io/crates/asyncapi-rust)
[![Documentation](https://docs.rs/asyncapi-rust/badge.svg)](https://docs.rs/asyncapi-rust)
[![codecov](https://codecov.io/gh/mlilback/asyncapi-rust/graph/badge.svg)](https://codecov.io/gh/mlilback/asyncapi-rust)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

**AsyncAPI 3.0 specification generation for Rust WebSockets and async protocols**

Generate AsyncAPI documentation directly from your Rust code using procedural macros. Similar to how `utoipa` generates OpenAPI specs for REST APIs, `asyncapi-rust` generates AsyncAPI specs for WebSocket and other async protocols.

## Table of Contents

- [Features](#features)
- [Migrating from 0.7.x](#migrating-from-07x)
- [Migrating from 0.6.x](#migrating-from-06x)
- [Migrating from 0.5.x](#migrating-from-05x)
- [Migrating from 0.4.x](#migrating-from-04x)
- [Migrating from 0.3.x](#migrating-from-03x)
- [Migrating from 0.2.x](#migrating-from-02x)
- [Quick Start](#quick-start)
  - [Message Integration](#message-integration)
  - [Server Variables and Channel Parameters](#server-variables-and-channel-parameters)
  - [Message Naming and Disambiguation](#message-naming-and-disambiguation)
  - [Message Headers and Correlation IDs](#message-headers-and-correlation-ids)
  - [Request/Reply Operations](#requestreply-operations)
  - [Tags](#tags)
  - [Specification Extensions](#specification-extensions)
  - [Security](#security)
- [Examples](#examples)
- [Motivation](#motivation)
- [Comparison: Manual vs Generated](#comparison-manual-vs-generated)
- [Supported Frameworks](#supported-frameworks)
- [Binary Protocol Support](#binary-protocol-support)
- [DateTime Support (Chrono)](#datetime-support-chrono)
- [Generating Specification Files](#generating-specification-files)
- [Documentation](#documentation)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)
- [Statement on AI/LLM Usage](#statement-on-aillm-usage)
- [Acknowledgments](#acknowledgments)

## Features

- 🦀 **Code-first**: Generate specs from Rust types, not YAML
- ⚡ **Compile-time**: Zero runtime cost, all generation at build time
- 🔒 **Type-safe**: Compile errors if documentation drifts from code
- 🎯 **Familiar**: Follows patterns from [`utoipa`](https://crates.io/crates/utoipa), [`serde`](https://serde.rs), and [`clap`](https://crates.io/crates/clap)
- 🌐 **Framework agnostic**: Works with actix-ws, axum, or any serde-compatible types
- 📦 **Binary protocols**: Support for mixed text/binary WebSocket messages (Arrow IPC, Protobuf, etc.)
- 🔌 **Protocol bindings**: MQTT server, operation, and message bindings (more protocols planned)
- 🏷️ **Tags**: Declare once, reference from servers, channels, operations, and messages
- 🧩 **Specification extensions**: Add `x-` fields to any generated object
- 📨 **Message headers and correlation IDs**: Describe headers with a Rust type
- 🔐 **Security schemes**: API keys, HTTP auth, OAuth2, OpenID Connect and SASL, checked at compile time

## Migrating from 0.7.x

**New in 0.8.0:** message headers and correlation IDs.

`Message` gained `headers` and `correlation_id` fields. Both are `Option<_>`, and `Message` derives `Default`, so only exhaustive struct literals need updating; add `..Default::default()`. The new model types are `CorrelationId` and `CorrelationIdRef`.

## Migrating from 0.6.x

**New in 0.7.0:** security schemes.

`Server` and `Operation` gained a `security` field, and `Components` gained `security_schemes`. All are `Option<_>`, and all three types derive `Default`, so only exhaustive struct literals need updating; add `..Default::default()`. The new model types are `SecurityScheme`, `SecuritySchemeRef`, `SecuritySchemeType`, `SecuritySchemeLocation`, `OAuthFlows` and `OAuthFlow`.

## Migrating from 0.5.x

**The minimum supported Rust version is now 1.88** (was 1.85).

**New in 0.6.0:** request/reply operations, tags, specification extensions (`x-` fields), titles, summaries and descriptions on channels and operations, and fixes for tag discriminants on newtype enum variants and for container `rename_all` on tagged enums.

`Channel` gained `title`, `summary` and `description` fields, and `Operation` gained those three plus `reply`. All are `Option<_>`, and `Channel` now derives `Default` (as `Operation` already did), so deserialization, `..Default::default()`, and read-only access compile unchanged. **If you construct `Channel` or `Operation` with an explicit struct literal**, add the new fields or use the spread:

```rust
let channel = asyncapi_rust::Channel {
    address: Some("/ws/chat".to_string()),
    messages: None,
    parameters: None,
    ..Default::default()
};
```

Tags add a `tags` field to `Info`, `Server`, `Channel`, `Operation`, and `Message`, and a `tags` field to `Components`. `Info` now derives `Default` for the same reason. All are `Option<_>` with `#[serde(default)]`, so only explicit struct literals need updating.

Specification extensions add an `extensions: IndexMap<String, serde_json::Value>` field to `AsyncApiSpec`, `Info`, `Server`, `ServerVariable`, `Channel`, `Parameter`, `Message`, `Operation`, `OperationReply`, `OperationReplyAddress`, `Components`, and `Tag`. `ServerVariable`, `Parameter`, and `Components` now derive `Default`, so every one of these can take `..Default::default()`. On deserialization the field collects the object's `x-` keys; other unrecognized keys are still dropped.

`description` on `#[asyncapi_channel(...)]` and `#[asyncapi_operation(...)]` was previously accepted and silently discarded; it is now emitted. If you had descriptions on those attributes, they will start appearing in the generated document.

Generated payload schemas for **internally-tagged newtype enum variants** now carry their tag discriminant. Previously a variant like `UserJoin(UserJoin)` produced a bare `{"$ref": "..."}`, omitting the `"type": {"const": "user.join"}` that serde actually puts on the wire; it now emits the `$ref` alongside the tag property, as JSON Schema 2020-12 allows. Consumers validating against the old schema were accepting messages without checking the discriminant.

Internally tagged enums now honor a container-level `#[serde(rename_all = "...")]` when matching each variant to its payload schema. Previously a variant like `NextTrack` under `rename_all = "snake_case"` missed its `next_track` schema, and its message payload fell back to the whole enum's `oneOf`.

## Migrating from 0.4.x

**New in 0.5.0:** protocol bindings. `Server`, `Operation`, and `Message` each gained a `bindings` field, and MQTT server/operation/message bindings can now be declared with `mqtt(...)` inside the `#[asyncapi_server(...)]`, `#[asyncapi_operation(...)]`, and `#[asyncapi(...)]` attributes. See [`examples/mqtt_bindings.rs`](asyncapi-rust/examples/mqtt_bindings.rs).

The `bindings` field is `Option<_>` with `#[serde(default)]` and `Default`, so deserialization, `..Default::default()`, and read-only access compile unchanged. **If you construct `Server`, `Operation`, or `Message` with an explicit struct literal** (e.g. in tests or a custom spec builder), add the new field:

```rust
let server = asyncapi_rust::Server {
    // ...existing fields...
    bindings: None,
};
```

## Migrating from 0.3.x

**Breaking change in 0.4.0:** all map-typed fields on model structs (`servers`, `channels`, `operations`, `components.messages`, `components.schemas`, `properties`, etc.) changed from `std::collections::HashMap` to `indexmap::IndexMap`. This makes generated spec output byte-stable across builds — previously `HashMap`'s random iteration order caused churn in downstream TypeScript codegen and other consumers even when the API hadn't changed.

If you construct model structs directly (e.g. in tests or a custom spec builder), replace `HashMap::new()` with `IndexMap::new()`. `indexmap` is re-exported from `asyncapi_rust` so you don't need to add it to your own `Cargo.toml`:

```rust
use asyncapi_rust::indexmap::IndexMap;

let mut servers = IndexMap::new();
servers.insert("production".to_string(), my_server);
```

Code that only _reads_ from these fields (iterating, `.get()`, `.contains_key()`) compiles unchanged — `IndexMap` has the same API as `HashMap` for read operations.

## Migrating from 0.2.x

**Breaking change in 0.3.0:** message names in `components.messages` and `asyncapi_message_names()` now derive from the **Rust variant identifier**, not the serde rename string.

| Before (0.2.x) | After (0.3.0) |
|----------------|---------------|
| `messages.get("user.join")` | `messages.get("UserJoin")` |
| `asyncapi_message_names()` → `["user.join", …]` | `asyncapi_message_names()` → `["UserJoin", …]` |

The serde rename string remains the wire discriminant inside the payload schema — wire format is unchanged.

Other 0.3.0 additions:
- `#[asyncapi(message_name = "CustomName")]` per-variant override for disambiguation
- Runtime collision detection: two enums sharing a variant identifier in the same document panic with a clear error instead of silently overwriting
- `Schema::Any` handles `serde_json::Value` fields without panicking
- AsyncAPI 3.0–compliant `Parameter` object (removed `schema`, added `default`, `enum_values`, `examples`, `location`)
- Shared `$defs` are hoisted to `components.schemas`; message payloads reference them via `$ref: "#/components/schemas/X"`

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
asyncapi-rust = "0.7"
serde = { version = "1.0", features = ["derive"] }
schemars = { version = "1.1", features = ["derive"] }

# Optional: for chrono datetime support in schemas
chrono = { version = "0.4", features = ["serde"] }
schemars = { version = "1.1", features = ["derive", "chrono04"] }
```

Define your WebSocket messages:

```rust
use asyncapi_rust::{schemars::JsonSchema, ToAsyncApiMessage};
use serde::{Deserialize, Serialize};

/// WebSocket messages for a chat application
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum ChatMessage {
    /// User joins a chat room
    #[serde(rename = "user.join")]
    UserJoin { username: String, room: String },

    /// Send a chat message
    #[serde(rename = "chat.message")]
    Chat { username: String, room: String, text: String },
}

fn main() {
    // Get message names — returns Rust variant identifiers, not serde rename strings
    let names = ChatMessage::asyncapi_message_names();
    println!("Messages: {:?}", names); // ["UserJoin", "Chat"]

    // Generate messages with JSON schemas
    let messages = ChatMessage::asyncapi_messages();

    // Each message includes:
    // - name and title
    // - contentType: "application/json"
    // - payload: Full JSON Schema from schemars

    let json = serde_json::to_string_pretty(&messages).unwrap();
    println!("{}", json);
}
```

### Message Integration

Combine message types into complete specifications using `#[asyncapi_messages(...)]`:

```rust
use asyncapi_rust::{AsyncApi, ToAsyncApiMessage, schemars::JsonSchema};
use serde::{Deserialize, Serialize};

// Define your message types
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum ChatMessage {
    #[serde(rename = "user.join")]
    UserJoin { username: String, room: String },

    #[serde(rename = "chat.message")]
    Chat { username: String, text: String },
}

// Reference message types in your API spec
#[derive(AsyncApi)]
#[asyncapi(title = "Chat API", version = "1.0.0")]
#[asyncapi_messages(ChatMessage)]  // Automatically includes all messages
struct ChatApi;

fn main() {
    let spec = ChatApi::asyncapi_spec();
    // spec.components.messages now contains all ChatMessage variants
    // with full JSON schemas
}
```

The `#[asyncapi_messages(...)]` attribute automatically populates the `components/messages` section with:
- All message definitions from referenced types
- Complete JSON schemas generated from Rust types
- Message metadata (name, summary, description, content-type)

### Server Variables and Channel Parameters

Define dynamic server paths and channel parameters for WebSocket connections:

```rust
use asyncapi_rust::AsyncApi;

#[derive(AsyncApi)]
#[asyncapi(title = "User WebSocket API", version = "1.0.0")]
#[asyncapi_server(
    name = "production",
    host = "api.enlightenhq.com",
    protocol = "wss",
    pathname = "/api/ws/{userId}",
    variable(
        name = "userId",
        description = "Authenticated user ID",
        examples = ["12", "13"]
    )
)]
#[asyncapi_channel(
    name = "rtMessaging",
    address = "/api/ws/{userId}",
    parameter(
        name = "userId",
        description = "User ID for this WebSocket connection",
        examples = ["42", "100"]
    )
)]
struct UserApi;
```

**Server variables** define placeholders in server URLs with:
- `name`: Variable name (required)
- `description`: Human-readable description
- `examples`: Example values for documentation
- `default`: Default value if not provided
- `enum_values`: Restricted set of allowed values

**Channel parameters** define path parameters with:
- `name`: Parameter name (required)
- `description`: Human-readable description
- `default`: Default value if not provided
- `enum_values`: Restricted set of allowed values (e.g., `["v1", "v2"]`)
- `examples`: Example values for documentation (e.g., `["42", "100"]`)
- `location`: Runtime expression for the parameter's location

### Message Naming and Disambiguation

By default, message names in `components.messages` and `asyncapi_message_names()` are the **Rust variant identifiers** (`UserJoin`, `Chat`), not the serde rename strings (`"user.join"`, `"chat.message"`). The serde rename is preserved as the wire discriminant inside the payload schema.

If two `ToAsyncApiMessage` enums in the same AsyncAPI document share a variant identifier, the runtime detects the collision and panics with a clear message. Use `#[asyncapi(message_name = "…")]` to disambiguate:

```rust
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "message")]
pub enum Operation {
    #[serde(rename = "get-info")]
    GetInfo { project_id: i64 },
}

#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "message")]
pub enum OperationResponse {
    // Same wire discriminant as Operation::GetInfo, but a distinct message name
    #[serde(rename = "get-info")]
    #[asyncapi(message_name = "GetInfoResponse")]
    GetInfo { id: i64, label: String },
}
```

Both messages appear in `components.messages` under distinct keys (`GetInfo` and `GetInfoResponse`), with `"get-info"` as the wire value in both payload schemas.

`#[asyncapi(message_name = "…")]` attributes:
- `message_name = "CustomName"`: Override the default (variant ident) for a single variant
- An empty serde rename (`#[serde(rename = "")]`) automatically falls back to the variant identifier — no override needed

### Message Headers and Correlation IDs

`headers` takes a Rust type whose JSON schema describes the message's application headers. `correlation_id(...)` says where to find the ID used to trace a message or match a reply to its request:

```rust
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequestHeaders {
    /// Set by the client, echoed in the reply
    correlation_id: String,
    tenant: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum Question {
    #[asyncapi(
        headers = RequestHeaders,
        correlation_id(location = "$message.header#/correlationId", description = "Matches an answer to its question")
    )]
    Ask { text: String },
}
```

On an enum, put both on the variants, since each variant is its own message. `location` is a runtime expression, `$message.header#/...` or `$message.payload#/...`, and anything else is a compile error. Whether the field it points to exists is not checked. The headers type has to serialize as a map; generating the spec panics if its schema is some other type. Protocol headers don't belong here, only the ones your application defines. See [`examples/message_headers.rs`](asyncapi-rust/examples/message_headers.rs).

### Request/Reply Operations

Operations that expect an answer describe it with `reply(...)`:

```rust
#[derive(AsyncApi)]
#[asyncapi(title = "Reply API", version = "1.0.0")]
#[asyncapi_channel(name = "ask", address = "/ask", description = "Incoming questions")]
#[asyncapi_channel(name = "answers", address = "/answers")]
#[asyncapi_operation(
    name = "askQuestion",
    action = "send",
    channel = "ask",
    description = "Ask a question and await the answer",
    messages = [Question],
    reply(
        channel = "answers",
        address(location = "$message.header#/replyTo", description = "Where to answer"),
        messages = [Answer]
    )
)]
struct ChatApi;
```

`reply(...)` accepts:
- `channel`: The channel the reply is sent to. Must be a declared channel — an unknown name is a compile error.
- `address(location, description)`: A runtime expression for the reply destination. `location` is required when `address` is given.
- `messages`: Message types the reply may carry. Requires `channel`, since replies reference the reply channel's messages.

At least one of `channel` or `address` is required. Reply message types are added to the reply channel and to `components.messages` automatically, so the generated `$ref`s all resolve.

`description` is also accepted on `#[asyncapi_channel(...)]` and `#[asyncapi_operation(...)]` and emitted on the corresponding object.

### Tags

Tags categorize servers, channels, operations, and messages. Declare each one once with `#[asyncapi_tag(...)]`, then reference it by name:

```rust
#[derive(AsyncApi)]
#[asyncapi(title = "Chat API", version = "1.0.0", tags = ["public"])]
#[asyncapi_tag(name = "public", description = "Stable, publicly documented surface")]
#[asyncapi_tag(name = "chat", description = "Chat room messaging")]
#[asyncapi_server(name = "production", host = "api.example.com", protocol = "wss", tags = ["public"])]
#[asyncapi_channel(name = "chat", address = "/ws/chat", tags = ["chat"])]
#[asyncapi_operation(
    name = "sendChatMessage",
    action = "send",
    channel = "chat",
    messages = [ChatMessage],
    tags = ["chat", "public"]
)]
struct ChatApi;
```

Messages carry tags through their own `#[asyncapi(...)]` attribute:

```rust
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum ChatMessage {
    #[asyncapi(summary = "User joins", tags = ["chat"])]
    UserJoin { username: String, room: String },
}
```

Each declaration becomes one entry in `components.tags`, and every use site emits a `$ref` to it:

```json
{
  "channels": {
    "chat": { "address": "/ws/chat", "tags": [{ "$ref": "#/components/tags/chat" }] }
  },
  "components": {
    "tags": { "chat": { "name": "chat", "description": "Chat room messaging" } }
  }
}
```

Referencing a tag that was never declared is a compile error:

```
error: unknown tag "chatt" on operation 'sendChatMessage'; declare it with #[asyncapi_tag(name = "chatt", ...)]
```

Tags on messages are the one exception: `ToAsyncApiMessage` can't see the API struct's declarations, so those names are emitted without validation.

### Specification Extensions

AsyncAPI lets most objects carry extra fields whose names start with `x-`. Add them with `extensions(...)` on any of the attributes, including the nested `variable(...)`, `parameter(...)`, `reply(...)`, `address(...)`, and `correlation_id(...)`. `#[asyncapi(...)]` on the API struct takes `extensions(...)` for the document root and `info_extensions(...)` for `info`:

```rust
const MAX_ROOMS: u32 = 50;

#[derive(AsyncApi)]
#[asyncapi(
    title = "Chat API",
    version = "1.0.0",
    info_extensions("x-logo" = { "url": "https://example.com/logo.png" })
)]
#[asyncapi_channel(
    name = "chat",
    address = "/ws/chat",
    extensions("x-owner" = "chat-team", "x-limits" = { "rooms": MAX_ROOMS })
)]
struct ChatApi;

#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum ChatMessage {
    #[asyncapi(extensions("x-deprecated-in" = "2.0"))]
    LegacyPing,
}
```

Each value is passed to `serde_json::json!`, so it can be a JSON literal, an inline object or array, or a Rust expression such as `MAX_ROOMS`. The fields appear inline on the object:

```json
{
  "channels": {
    "chat": { "address": "/ws/chat", "x-owner": "chat-team", "x-limits": { "rooms": 50 } }
  }
}
```

A key that doesn't start with `x-`, or a key repeated on the same object, is a compile error. The `extensions` map on the model types holds the same fields for code that builds or reads a spec directly, and only its `x-` keys are serialized.

### Security

Declare each security scheme once with `#[asyncapi_security_scheme(...)]`, then reference it by name from servers and operations:

```rust
#[derive(AsyncApi)]
#[asyncapi(title = "Chat API", version = "1.0.0")]
#[asyncapi_security_scheme(name = "apiKey", type = "httpApiKey", param_name = "X-API-Key", in = "header")]
#[asyncapi_security_scheme(name = "session", type = "http", scheme = "bearer", bearer_format = "JWT")]
#[asyncapi_security_scheme(
    name = "adminOAuth",
    type = "oauth2",
    flows(authorization_code(
        authorization_url = "https://auth.example.com/authorize",
        token_url = "https://auth.example.com/token",
        available_scopes("rooms:admin" = "Open and close rooms")
    )),
    scopes = ["rooms:admin"]
)]
#[asyncapi_server(name = "production", host = "api.example.com", protocol = "wss", security = ["apiKey", "session"])]
#[asyncapi_channel(name = "admin", address = "/ws/admin")]
#[asyncapi_operation(
    name = "closeRoom",
    action = "send",
    channel = "admin",
    messages = [AdminMessage],
    security = ["adminOAuth"]
)]
struct ChatApi;
```

Each scheme becomes an entry in `components.securitySchemes`, and each use site emits a `$ref`:

```json
{
  "servers": {
    "production": {
      "security": [
        { "$ref": "#/components/securitySchemes/apiKey" },
        { "$ref": "#/components/securitySchemes/session" }
      ]
    }
  },
  "components": {
    "securitySchemes": {
      "apiKey": { "type": "httpApiKey", "name": "X-API-Key", "in": "header" }
    }
  }
}
```

The attribute uses the spec's field names, with one exception: the spec's `name` (the header, query or cookie parameter) is `param_name`, because `name` identifies the scheme. All thirteen AsyncAPI 3.0 scheme types are supported.

These are checked at compile time:

- a field the scheme's `type` requires is missing, or a field doesn't apply to that `type`
- an `in` value isn't valid for the type
- an OAuth2 flow is missing the URL its kind requires
- a needed scope isn't offered by any flow
- `security = [...]` names a scheme that was never declared

The schemes in one `security` list are alternatives: any one of them authorizes the connection or operation. Operation security adds to server security; where both apply, both must be satisfied. See [`examples/security.rs`](asyncapi-rust/examples/security.rs).

## Examples

See working examples in the `examples/` directory:

- **`simple.rs`** - Basic message types with schema generation
- **`chat_api.rs`** - Complete AsyncAPI 3.0 specification with server, channels, and operations
- **`message_integration.rs`** - Automatic message integration with `#[asyncapi_messages(...)]`
- **`server_variables.rs`** - Server variables and channel parameters for dynamic paths
- **`mqtt_bindings.rs`** - MQTT server, operation, and message protocol bindings
- **`request_reply.rs`** - Request/reply operations with `reply(...)`
- **`message_headers.rs`** - Message headers and correlation IDs
- **`tags.rs`** - Reusable tags on servers, channels, operations, and messages
- **`security.rs`** - Security schemes on servers and operations
- **`asyncapi_derive.rs`** - Using `#[derive(AsyncApi)]` for specs
- **`full_asyncapi_derive.rs`** - Complete spec with servers, channels, operations
- **`generate_spec_file.rs`** - Generating specification files
- **`actix_websocket.rs`** - Real-world actix-web + actix-ws integration
- **`axum_websocket.rs`** - Real-world axum WebSocket integration
- **`framework_integration_guide.rs`** - Comprehensive framework integration guide

Run any example:
```bash
cargo run --example simple
cargo run --example message_integration
cargo run --example server_variables
cargo run --example mqtt_bindings
```

## Motivation

Manually maintaining AsyncAPI specifications is error-prone and time-consuming:

- ❌ Type changes in Rust require manual YAML updates
- ❌ No compile-time validation of documentation accuracy
- ❌ Easy for docs to drift from implementation
- ❌ Repetitive work defining the same types twice

**asyncapi-rust solves this** by generating AsyncAPI specs directly from your Rust types, providing a single source of truth with compile-time guarantees.

## Comparison: Manual vs Generated

**Before (Manual YAML):**
```yaml
# asyncapi.yaml - must keep in sync manually!
components:
  messages:
    SendMessage:
      payload:
        type: object
        properties:
          type: { type: string, const: SendMessage }
          room: { type: string }
          text: { type: string }
```

**After (Generated from Rust):**
```rust
/// Send a chat message
#[derive(Serialize, Deserialize, ToAsyncApiMessage)]
#[serde(tag = "type", rename = "SendMessage")]
pub struct SendMessage {
    pub room: String,
    pub text: String,
}
// AsyncAPI YAML generated automatically at compile time!
```

## Supported Frameworks

- ✅ **actix-ws** - Full integration with actix-web WebSocket handlers
- ✅ **axum** - Integration with axum WebSocket routes
- 🔄 **Framework-agnostic** - Works with any serde-compatible message types

## Binary Protocol Support

Document binary WebSocket messages (Arrow IPC, Protobuf, MessagePack):

```rust
/// Binary data stream
#[derive(ToAsyncApiMessage)]
#[asyncapi(
    content_type = "application/octet-stream",
    triggers_binary,
    description = "Raw binary data payload",
)]
pub struct BinaryData;
```

## DateTime Support (Chrono)

asyncapi-rust uses `schemars 1.1` with full support for `chrono` datetime types:

```rust
use asyncapi_rust::{schemars::JsonSchema, ToAsyncApiMessage};
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum TimestampedMessage {
    /// Event with timestamp
    Event {
        timestamp: DateTime<Utc>,     // RFC3339 format
        created_at: NaiveDateTime,    // ISO8601 without timezone
        message: String,
    },
}
```

**Cargo.toml configuration:**
```toml
[dependencies]
asyncapi-rust = "0.7"
chrono = { version = "0.4", features = ["serde"] }
schemars = { version = "1.1", features = ["derive", "chrono04"] }
```

The `chrono04` feature in schemars enables proper JSON schema generation for chrono datetime types. Without this feature, you would need to use `#[schemars(skip)]` and lose schema information for datetime fields.

## Generating Specification Files

### Standalone Binary (Recommended)

Create a separate binary in your project to generate AsyncAPI specs:

```rust
// bin/generate-asyncapi.rs
use my_project::MyApi;
use asyncapi_rust::AsyncApi;

fn main() {
    let spec = MyApi::asyncapi_spec();
    let json = serde_json::to_string_pretty(&spec)
        .expect("Failed to serialize spec");

    std::fs::write("docs/asyncapi.json", json)
        .expect("Failed to write spec file");

    println!("✅ Generated docs/asyncapi.json");
}
```

Run with:
```bash
cargo run --bin generate-asyncapi
```

**Benefits:**
- Simple to implement and use
- Works with any build system
- Can commit generated spec to git for CI/CD
- Easy to integrate into workflows

### Including in Rustdoc

You can include the generated spec in your crate's documentation:

```rust
#[doc = include_str!("../docs/asyncapi.json")]
#[derive(AsyncApi)]
#[asyncapi(title = "My API", version = "1.0.0")]
struct MyApi;
```

This embeds the AsyncAPI specification directly in your rustdoc output, making it accessible alongside your Rust API documentation.

**Workflow:**
1. Generate the spec file: `cargo run --bin generate-asyncapi`
2. Build docs: `cargo doc`
3. The AsyncAPI spec will be visible in the rustdoc for `MyApi`

### Future: Cargo Plugin

A `cargo-asyncapi` plugin for automatic spec generation is planned for a future release. This would allow:

```bash
cargo asyncapi generate
cargo asyncapi serve  # Start AsyncAPI UI viewer
```

## Documentation

- [API Documentation](https://docs.rs/asyncapi-rust)
- [User Guide](docs/guide.md)
- [Migration from Manual Specs](docs/migration.md)
- [Binary Protocol Support](docs/binary-protocols.md)

## Roadmap

- [x] Core macro implementation
- [x] actix-ws integration
- [x] axum integration
- [x] Binary message support
- [x] Protocol bindings (MQTT)
- [ ] Additional protocol bindings (Kafka, AMQP, WebSocket, etc.)
- [ ] Embedded AsyncAPI UI
- [ ] Additional framework support (tonic/gRPC, Rocket, Warp)
- [ ] Cargo plugin (`cargo-asyncapi`) for automated spec generation
- [x] ~98% test coverage (measured by cargo-tarpaulin)

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Statement on AI/LLM Usage

There has been a lot of discussion in the Rust community about usage of AI and LLMs. This project has been implemented with the assistance of Claude Code, but it is *not* vibe-coded. In a few years, using AI Tools will be common practice and these arguments will seem as quaint as those made decades ago against the use of IDEs. A human has designed this project and reviewed all code.

## Acknowledgments

Inspired by:
- [utoipa](https://github.com/juhaku/utoipa) - OpenAPI code generation for Rust
- [AsyncAPI Initiative](https://www.asyncapi.com/) - AsyncAPI specification

---

**Author:** Mark Lilback (mark@lilback.com)
**Repository:** https://github.com/mlilback/asyncapi-rust
