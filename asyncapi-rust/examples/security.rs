//! Securing servers and operations
//!
//! Demonstrates `#[asyncapi_security_scheme(...)]` and the `security = [...]`
//! references that point at it. Each declaration becomes one entry in
//! `components.securitySchemes`; servers and operations reference it by name.
//!
//! The schemes in one `security` list are alternatives: satisfying any one of
//! them is enough. Operation security adds to server security; where both
//! apply, both must be satisfied.
//!
//! Run with: `cargo run --example security`

use asyncapi_rust::{AsyncApi, ToAsyncApiMessage, schemars::JsonSchema};
use serde::{Deserialize, Serialize};

/// Messages exchanged on the chat channel
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum ChatMessage {
    /// A user posts to a room
    #[serde(rename = "chat.message")]
    #[asyncapi(summary = "Post a chat message")]
    Chat {
        /// Target room
        room: String,
        /// Message text
        text: String,
    },

    /// An operator closes a room
    #[serde(rename = "room.close")]
    #[asyncapi(summary = "Close a room")]
    CloseRoom {
        /// Room to close
        room: String,
    },
}

#[derive(AsyncApi)]
#[asyncapi(
    title = "Secured Chat API",
    version = "1.0.0",
    description = "Demonstrates security schemes"
)]
// A key in a header, for service-to-service clients
#[asyncapi_security_scheme(
    name = "apiKey",
    type = "httpApiKey",
    param_name = "X-API-Key",
    in = "header",
    description = "Key issued per client application"
)]
// A bearer token, for browser clients that already hold a session JWT
#[asyncapi_security_scheme(
    name = "session",
    type = "http",
    scheme = "bearer",
    bearer_format = "JWT"
)]
// OAuth2 for the admin operation, which needs the `rooms:admin` scope
#[asyncapi_security_scheme(
    name = "adminOAuth",
    type = "oauth2",
    description = "Operator access",
    flows(authorization_code(
        authorization_url = "https://auth.example.com/authorize",
        token_url = "https://auth.example.com/token",
        refresh_url = "https://auth.example.com/refresh",
        available_scopes(
            "rooms:read" = "Read room state",
            "rooms:admin" = "Open and close rooms"
        )
    )),
    scopes = ["rooms:admin"]
)]
#[asyncapi_server(
    name = "production",
    host = "api.example.com",
    protocol = "wss",
    description = "Production WebSocket server",
    security = ["apiKey", "session"]
)]
#[asyncapi_channel(name = "chat", address = "/ws/chat", description = "Chat room traffic")]
#[asyncapi_channel(
    name = "admin",
    address = "/ws/admin",
    description = "Room administration"
)]
#[asyncapi_operation(
    name = "sendChatMessage",
    action = "send",
    channel = "chat",
    messages = [ChatMessage]
)]
#[asyncapi_operation(
    name = "closeRoom",
    action = "send",
    channel = "admin",
    description = "Close a room; needs an operator token on top of the connection's credentials",
    messages = [ChatMessage],
    security = ["adminOAuth"]
)]
pub struct SecuredChatApi;

fn main() {
    let spec = SecuredChatApi::asyncapi_spec();
    println!("{}", serde_json::to_string_pretty(&spec).unwrap());
}
