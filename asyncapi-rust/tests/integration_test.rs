use asyncapi_rust::{AsyncApi, ToAsyncApiMessage, schemars::JsonSchema};
use serde::{Deserialize, Serialize};

// Test basic enum without serde attributes
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
pub enum BasicMessage {
    Ping,
    Pong,
}

// Test enum with serde tag
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum TaggedMessage {
    Echo { text: String },
    Broadcast { room: String, text: String },
}

// Test enum with serde rename on variants
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "message")]
pub enum RenamedMessage {
    #[serde(rename = "user.join")]
    UserJoin { username: String },
    #[serde(rename = "user.leave")]
    UserLeave { username: String },
    #[serde(rename = "chat.message")]
    ChatMessage { username: String, text: String },
}

// Test struct
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
pub struct SimpleMessage {
    pub id: u64,
    pub text: String,
}

// Test enum with asyncapi attributes
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
pub enum DocumentedMessage {
    /// Join a room
    #[asyncapi(
        summary = "User joins a chat room",
        description = "Sent when a user enters a room"
    )]
    Join { username: String, room: String },

    /// Leave a room
    #[asyncapi(
        summary = "User leaves a chat room",
        description = "Sent when a user exits a room",
        title = "Leave Room"
    )]
    Leave { username: String, room: String },

    /// Binary file transfer
    #[asyncapi(content_type = "application/octet-stream")]
    File { filename: String, data: Vec<u8> },

    /// Binary data with triggers_binary flag
    #[asyncapi(triggers_binary)]
    Binary { data: Vec<u8> },
}

#[test]
fn test_basic_enum_messages() {
    let names = BasicMessage::asyncapi_message_names();
    assert_eq!(names, vec!["Ping", "Pong"]);
    assert_eq!(BasicMessage::asyncapi_message_count(), 2);
    assert_eq!(BasicMessage::asyncapi_tag_field(), None);
}

#[test]
fn test_tagged_enum() {
    let names = TaggedMessage::asyncapi_message_names();
    assert_eq!(names, vec!["Echo", "Broadcast"]);
    assert_eq!(TaggedMessage::asyncapi_message_count(), 2);
    assert_eq!(TaggedMessage::asyncapi_tag_field(), Some("type"));
}

#[test]
fn test_renamed_enum() {
    let names = RenamedMessage::asyncapi_message_names();
    // Message names are variant identifiers, not serde rename strings.
    // The serde rename ("user.join" etc.) stays as the wire discriminant in the payload schema.
    assert_eq!(names, vec!["UserJoin", "UserLeave", "ChatMessage"]);
    assert_eq!(RenamedMessage::asyncapi_message_count(), 3);
    assert_eq!(RenamedMessage::asyncapi_tag_field(), Some("message"));
}

#[test]
fn test_struct_message() {
    let names = SimpleMessage::asyncapi_message_names();
    assert_eq!(names, vec!["SimpleMessage"]);
    assert_eq!(SimpleMessage::asyncapi_message_count(), 1);
    assert_eq!(SimpleMessage::asyncapi_tag_field(), None);
}

#[test]
fn test_schema_generation() {
    let messages = SimpleMessage::asyncapi_messages();
    assert_eq!(messages.len(), 1);

    let message = &messages[0];
    assert_eq!(message.name, Some("SimpleMessage".to_string()));
    assert_eq!(message.content_type, Some("application/json".to_string()));
    assert!(message.payload.is_some());

    // Verify the schema was generated
    if let Some(schema) = &message.payload {
        // Schema should have been converted from schemars output
        // Just verify it exists - the exact structure depends on schemars
        assert!(matches!(schema, asyncapi_rust::Schema::Object(_)));
    }
}

#[test]
fn test_enum_schema_generation() {
    let messages = TaggedMessage::asyncapi_messages();
    assert_eq!(messages.len(), 2);

    let echo = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("Echo"))
        .expect("Echo message should exist");
    let broadcast = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("Broadcast"))
        .expect("Broadcast message should exist");

    // Each message must carry only its own variant schema — no top-level oneOf
    let echo_json = serde_json::to_value(&echo.payload).unwrap();
    let broadcast_json = serde_json::to_value(&broadcast.payload).unwrap();

    assert!(
        echo_json.get("oneOf").is_none(),
        "Echo payload must not be the whole-enum oneOf"
    );
    assert!(
        broadcast_json.get("oneOf").is_none(),
        "Broadcast payload must not be the whole-enum oneOf"
    );

    // Each payload must contain the const for its own discriminant only
    let echo_type_const = echo_json
        .pointer("/properties/type/const")
        .and_then(|v| v.as_str());
    assert_eq!(echo_type_const, Some("Echo"));

    let broadcast_type_const = broadcast_json
        .pointer("/properties/type/const")
        .and_then(|v| v.as_str());
    assert_eq!(broadcast_type_const, Some("Broadcast"));
}

// Regression for #6: per-variant schemas work with a non-"type" tag field name
#[test]
fn test_per_variant_schema_non_type_tag() {
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "message")]
    pub enum ChannelEvent {
        #[serde(rename = "channel-list")]
        ChannelList { channels: Vec<String> },
        #[serde(rename = "data-changed")]
        DataChanged { project_id: i64 },
    }

    let messages = ChannelEvent::asyncapi_messages();
    assert_eq!(messages.len(), 2);

    let channel_list = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("ChannelList"))
        .expect("ChannelList should exist");
    let data_changed = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("DataChanged"))
        .expect("DataChanged should exist");

    let cl_json = serde_json::to_value(&channel_list.payload).unwrap();
    let dc_json = serde_json::to_value(&data_changed.payload).unwrap();

    // Must be per-variant, not the whole union
    assert!(cl_json.get("oneOf").is_none());
    assert!(dc_json.get("oneOf").is_none());

    // Discriminant must match (tag field is "message", not "type")
    assert_eq!(
        cl_json
            .pointer("/properties/message/const")
            .and_then(|v| v.as_str()),
        Some("channel-list")
    );
    assert_eq!(
        dc_json
            .pointer("/properties/message/const")
            .and_then(|v| v.as_str()),
        Some("data-changed")
    );

    // channel-list payload must have "channels", not "project_id"
    assert!(cl_json.pointer("/properties/channels").is_some());
    assert!(cl_json.pointer("/properties/project_id").is_none());
}

// Variants named only through the container's `rename_all` still get per-variant schemas
#[test]
fn test_per_variant_schema_rename_all() {
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "action", rename_all = "snake_case")]
    pub enum Command {
        NextTrack { target: String },
        SetVolume { target: String, volume: f32 },
    }

    // Same enum with the keys in the other order
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(rename_all = "snake_case", tag = "action")]
    pub enum CommandReordered {
        NextTrack { target: String },
        SetVolume { target: String, volume: f32 },
    }

    assert_per_variant(Command::asyncapi_messages());
    assert_per_variant(CommandReordered::asyncapi_messages());
}

fn assert_per_variant(messages: Vec<asyncapi_rust::Message>) {
    assert_eq!(messages.len(), 2);

    let next_track = serde_json::to_value(&messages[0].payload).unwrap();
    let set_volume = serde_json::to_value(&messages[1].payload).unwrap();

    assert!(next_track.get("oneOf").is_none());
    assert!(set_volume.get("oneOf").is_none());
    assert_eq!(
        next_track
            .pointer("/properties/action/const")
            .and_then(|v| v.as_str()),
        Some("next_track")
    );
    assert_eq!(
        set_volume
            .pointer("/properties/action/const")
            .and_then(|v| v.as_str()),
        Some("set_volume")
    );
}

#[test]
fn test_asyncapi_attributes() {
    let messages = DocumentedMessage::asyncapi_messages();
    assert_eq!(messages.len(), 4);

    // Test Join message with summary and description
    let join = &messages[0];
    assert_eq!(join.name, Some("Join".to_string()));
    assert_eq!(join.summary, Some("User joins a chat room".to_string()));
    assert_eq!(
        join.description,
        Some("Sent when a user enters a room".to_string())
    );
    assert_eq!(join.content_type, Some("application/json".to_string()));

    // Test Leave message with custom title
    let leave = &messages[1];
    assert_eq!(leave.name, Some("Leave".to_string()));
    assert_eq!(leave.title, Some("Leave Room".to_string()));
    assert_eq!(leave.summary, Some("User leaves a chat room".to_string()));
    assert_eq!(
        leave.description,
        Some("Sent when a user exits a room".to_string())
    );

    // Test File message with custom content type
    let file = &messages[2];
    assert_eq!(file.name, Some("File".to_string()));
    assert_eq!(
        file.content_type,
        Some("application/octet-stream".to_string())
    );

    // Test Binary message with triggers_binary flag
    let binary = &messages[3];
    assert_eq!(binary.name, Some("Binary".to_string()));
    assert_eq!(
        binary.content_type,
        Some("application/octet-stream".to_string())
    );
}

// Test AsyncApi derive macro
#[derive(AsyncApi)]
#[asyncapi(
    title = "Test API",
    version = "1.0.0",
    description = "A test API specification"
)]
struct TestApi;

#[test]
fn test_asyncapi_derive() {
    let spec = TestApi::asyncapi_spec();

    // Verify basic fields
    assert_eq!(spec.asyncapi, "3.0.0");
    assert_eq!(spec.info.title, "Test API");
    assert_eq!(spec.info.version, "1.0.0");
    assert_eq!(
        spec.info.description,
        Some("A test API specification".to_string())
    );

    // Verify optional fields are None
    assert!(spec.servers.is_none());
    assert!(spec.channels.is_none());
    assert!(spec.operations.is_none());
    assert!(spec.components.is_none());
}

// Test AsyncApi without description
#[derive(AsyncApi)]
#[asyncapi(title = "Minimal API", version = "0.1.0")]
struct MinimalApi;

#[test]
fn test_asyncapi_minimal() {
    let spec = MinimalApi::asyncapi_spec();

    assert_eq!(spec.asyncapi, "3.0.0");
    assert_eq!(spec.info.title, "Minimal API");
    assert_eq!(spec.info.version, "0.1.0");
    assert_eq!(spec.info.description, None);
}

// Test AsyncApi with servers, channels, and operations
#[allow(clippy::duplicated_attributes)] // False positive - different operations can reference same channel
#[derive(AsyncApi)]
#[asyncapi(
    title = "Full API",
    version = "1.0.0",
    description = "Complete API spec"
)]
#[asyncapi_server(
    name = "production",
    host = "api.example.com",
    protocol = "wss",
    description = "Production server"
)]
#[asyncapi_server(name = "development", host = "localhost:8080", protocol = "ws")]
#[asyncapi_channel(name = "chat", address = "/ws/chat")]
#[asyncapi_operation(name = "sendMessage", action = "send", channel = "chat")]
#[asyncapi_operation(name = "receiveMessage", action = "receive", channel = "chat")]
struct FullApi;

#[test]
fn test_asyncapi_full() {
    let spec = FullApi::asyncapi_spec();

    // Verify Info
    assert_eq!(spec.info.title, "Full API");
    assert_eq!(spec.info.version, "1.0.0");
    assert_eq!(spec.info.description, Some("Complete API spec".to_string()));

    // Verify Servers
    let servers = spec.servers.expect("Should have servers");
    assert_eq!(servers.len(), 2);

    let prod_server = servers
        .get("production")
        .expect("Should have production server");
    assert_eq!(prod_server.host, "api.example.com");
    assert_eq!(prod_server.protocol, "wss");
    assert_eq!(
        prod_server.description,
        Some("Production server".to_string())
    );

    let dev_server = servers
        .get("development")
        .expect("Should have development server");
    assert_eq!(dev_server.host, "localhost:8080");
    assert_eq!(dev_server.protocol, "ws");
    assert_eq!(dev_server.description, None);

    // Verify Channels
    let channels = spec.channels.expect("Should have channels");
    assert_eq!(channels.len(), 1);

    let chat_channel = channels.get("chat").expect("Should have chat channel");
    assert_eq!(chat_channel.address, Some("/ws/chat".to_string()));

    // Verify Operations
    let operations = spec.operations.expect("Should have operations");
    assert_eq!(operations.len(), 2);

    let send_op = operations
        .get("sendMessage")
        .expect("Should have sendMessage operation");
    assert!(matches!(
        send_op.action,
        asyncapi_rust::OperationAction::Send
    ));
    assert_eq!(send_op.channel.reference, "#/channels/chat");

    let receive_op = operations
        .get("receiveMessage")
        .expect("Should have receiveMessage operation");
    assert!(matches!(
        receive_op.action,
        asyncapi_rust::OperationAction::Receive
    ));
    assert_eq!(receive_op.channel.reference, "#/channels/chat");
}

// Test AsyncApi with message integration
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
enum ApiMessage {
    #[serde(rename = "user.join")]
    #[asyncapi(summary = "User joins", description = "User enters a room")]
    UserJoin { username: String, room: String },

    #[serde(rename = "user.leave")]
    #[asyncapi(summary = "User leaves")]
    UserLeave { username: String, room: String },
}

#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
enum SystemMessage {
    #[serde(rename = "system.status")]
    #[asyncapi(summary = "System status")]
    SystemStatus { status: String },
}

#[derive(AsyncApi)]
#[asyncapi(title = "Message Integration API", version = "1.0.0")]
#[asyncapi_messages(ApiMessage, SystemMessage)]
struct MessageIntegrationApi;

#[test]
fn test_asyncapi_with_messages() {
    let spec = MessageIntegrationApi::asyncapi_spec();

    // Verify Info
    assert_eq!(spec.info.title, "Message Integration API");
    assert_eq!(spec.info.version, "1.0.0");

    // Verify Components exist and have messages
    let components = spec.components.expect("Should have components");
    let messages = components
        .messages
        .expect("Should have messages in components");

    // Verify we have all 3 messages (2 from ApiMessage, 1 from SystemMessage).
    // Keys and name fields use variant identifiers, not serde rename strings.
    assert_eq!(messages.len(), 3);

    // Verify UserJoin message
    let user_join = messages
        .get("UserJoin")
        .expect("Should have UserJoin message");
    assert_eq!(user_join.name, Some("UserJoin".to_string()));
    assert_eq!(user_join.summary, Some("User joins".to_string()));
    assert_eq!(
        user_join.description,
        Some("User enters a room".to_string())
    );
    assert!(user_join.payload.is_some());

    // Verify UserLeave message
    let user_leave = messages
        .get("UserLeave")
        .expect("Should have UserLeave message");
    assert_eq!(user_leave.name, Some("UserLeave".to_string()));
    assert_eq!(user_leave.summary, Some("User leaves".to_string()));

    // Verify SystemStatus message
    let system_status = messages
        .get("SystemStatus")
        .expect("Should have SystemStatus message");
    assert_eq!(system_status.name, Some("SystemStatus".to_string()));
    assert_eq!(system_status.summary, Some("System status".to_string()));
}

#[test]
fn test_asyncapi_operation_with_messages() {
    // Define message types for operations
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum ChatMessage {
        #[serde(rename = "user.join")]
        UserJoin { username: String, room: String },
        #[serde(rename = "chat.message")]
        ChatMessage { username: String, text: String },
    }

    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum SystemMessage {
        #[serde(rename = "system.status")]
        Status { status: String },
    }

    // Define API with operations that specify messages
    #[allow(clippy::duplicated_attributes)]
    #[derive(AsyncApi)]
    #[asyncapi(title = "Chat API", version = "1.0.0")]
    #[asyncapi_channel(name = "chat", address = "/ws/chat")]
    #[asyncapi_operation(name = "sendMessage", action = "send", channel = "chat", messages = [ChatMessage])]
    #[asyncapi_operation(name = "receiveMessage", action = "receive", channel = "chat", messages = [ChatMessage, SystemMessage])]
    #[asyncapi_messages(ChatMessage, SystemMessage)]
    struct ChatApi;

    let spec = ChatApi::asyncapi_spec();

    println!("{}", serde_json::to_string_pretty(&spec).unwrap());

    // Verify operations exist
    let operations = spec.operations.expect("Should have operations");
    assert_eq!(operations.len(), 2);

    // Verify sendMessage operation has messages
    let send_op = operations
        .get("sendMessage")
        .expect("Should have sendMessage operation");
    assert!(send_op.messages.is_some());
    let send_messages = send_op.messages.as_ref().unwrap();
    assert_eq!(send_messages.len(), 2); // ChatMessage has 2 variants

    // Verify receiveMessage operation has messages
    let receive_op = operations
        .get("receiveMessage")
        .expect("Should have receiveMessage operation");
    assert!(receive_op.messages.is_some());
    let receive_messages = receive_op.messages.as_ref().unwrap();
    assert_eq!(receive_messages.len(), 3); // ChatMessage (2 variants) + SystemMessage (1 variant)

    // Verify operation message references point to channel messages (not components directly)
    match &send_messages[0] {
        asyncapi_rust::MessageRef::Reference { reference } => {
            println!("{}", reference);
            assert!(
                reference == "#/channels/chat/messages/UserJoin"
                    || reference == "#/channels/chat/messages/ChatMessage"
            );
        }
        _ => panic!("Expected message reference"),
    }

    // Verify channels exist and have messages
    let channels = spec.channels.expect("Should have channels");
    assert_eq!(channels.len(), 1);

    let chat_channel = channels.get("chat").expect("Should have chat channel");
    assert!(chat_channel.messages.is_some());
    let channel_messages = chat_channel.messages.as_ref().unwrap();
    assert_eq!(channel_messages.len(), 3); // All unique messages from both operations

    // Verify channel messages reference components directly
    assert!(channel_messages.contains_key("UserJoin"));
    assert!(channel_messages.contains_key("ChatMessage"));
    assert!(channel_messages.contains_key("Status"));

    // Verify channel messages reference components (not other channels)
    match channel_messages.get("UserJoin").unwrap() {
        asyncapi_rust::MessageRef::Reference { reference } => {
            assert_eq!(reference, "#/components/messages/UserJoin");
        }
        _ => panic!("Expected message reference"),
    }
}

// Regression test for issue #4: ToAsyncApiMessage panics on enums with serde_json::Value fields
#[test]
fn test_enum_with_json_value_fields() {
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum MsgWithValue {
        #[serde(rename = "hello")]
        Hello { version: String },
        #[serde(rename = "result")]
        Result {
            ok: bool,
            #[serde(skip_serializing_if = "Option::is_none")]
            payload: Option<serde_json::Value>,
        },
    }

    // Should not panic
    let messages = MsgWithValue::asyncapi_messages();
    assert_eq!(messages.len(), 2);

    let hello = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("Hello"))
        .expect("Hello message should exist");
    assert!(hello.payload.is_some());

    let result = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("Result"))
        .expect("Result message should exist");
    assert!(result.payload.is_some());
}

// Regression for #7: shared $defs hoisted to components.schemas; payloads have no $defs block
// and $refs point to #/components/schemas/X instead of #/$defs/X.
#[test]
fn test_shared_defs_hoisted_to_components_schemas() {
    // SharedInfo will appear in schemars' $defs because it's used by multiple variants
    #[derive(Serialize, Deserialize, JsonSchema)]
    pub struct SharedInfo {
        pub id: i64,
        pub label: String,
    }

    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum EventMsg {
        #[serde(rename = "event-a")]
        EventA { info: SharedInfo },
        #[serde(rename = "event-b")]
        EventB { info: SharedInfo, extra: String },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Hoisting Test", version = "1.0.0")]
    #[asyncapi_messages(EventMsg)]
    struct HoistApi;

    // asyncapi_schemas() must expose the shared type
    let schemas = EventMsg::asyncapi_schemas();
    assert!(
        schemas.contains_key("SharedInfo"),
        "SharedInfo must appear in asyncapi_schemas()"
    );

    // No message payload may contain a $defs block
    let messages = EventMsg::asyncapi_messages();
    for msg in &messages {
        let payload_json = serde_json::to_value(&msg.payload).unwrap();
        assert!(
            payload_json.get("$defs").is_none(),
            "payload for '{}' must not contain $defs",
            msg.name.as_deref().unwrap_or("?")
        );
    }

    // Any $ref in a payload must point to #/components/schemas/, not #/$defs/
    fn find_bad_refs(v: &serde_json::Value) -> Vec<String> {
        let mut bad = Vec::new();
        match v {
            serde_json::Value::Object(map) => {
                if let Some(r) = map.get("$ref").and_then(|r| r.as_str())
                    && r.starts_with("#/$defs/")
                {
                    bad.push(r.to_string());
                }
                for val in map.values() {
                    bad.extend(find_bad_refs(val));
                }
            }
            serde_json::Value::Array(arr) => {
                for val in arr {
                    bad.extend(find_bad_refs(val));
                }
            }
            _ => {}
        }
        bad
    }

    for msg in &messages {
        let payload_json = serde_json::to_value(&msg.payload).unwrap();
        let bad = find_bad_refs(&payload_json);
        assert!(
            bad.is_empty(),
            "payload for '{}' still has #/$defs/ refs: {:?}",
            msg.name.as_deref().unwrap_or("?"),
            bad
        );
    }

    // The full spec must have components.schemas populated with SharedInfo
    let spec = HoistApi::asyncapi_spec();
    let comp_schemas = spec
        .components
        .as_ref()
        .and_then(|c| c.schemas.as_ref())
        .expect("components.schemas must be populated");

    assert!(
        comp_schemas.contains_key("SharedInfo"),
        "components.schemas must contain SharedInfo"
    );

    // And each message payload in components.messages must also be clean
    let comp_messages = spec
        .components
        .as_ref()
        .and_then(|c| c.messages.as_ref())
        .expect("components.messages must be populated");

    for (name, msg) in comp_messages {
        let payload_json = serde_json::to_value(&msg.payload).unwrap();
        assert!(
            payload_json.get("$defs").is_none(),
            "components.messages.{name}.payload must not contain $defs"
        );
        let bad = find_bad_refs(&payload_json);
        assert!(
            bad.is_empty(),
            "components.messages.{name}.payload has unrewritten refs: {bad:?}"
        );
    }
}

// Regression for #8: empty serde rename falls back to variant identifier
#[test]
fn test_empty_serde_rename_fallback() {
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "message")]
    pub enum ResponseMsg {
        #[serde(rename = "ok")]
        Ok { value: String },
        #[serde(rename = "")]
        Empty,
    }

    let names = ResponseMsg::asyncapi_message_names();
    // "Empty" (variant ident) not "" (serde rename)
    assert!(
        names.contains(&"Empty"),
        "empty serde rename must fall back to variant ident; got: {names:?}"
    );
    assert!(
        !names.contains(&""),
        "empty string must not appear as a message name; got: {names:?}"
    );

    let messages = ResponseMsg::asyncapi_messages();
    assert!(
        messages.iter().any(|m| m.name.as_deref() == Some("Empty")),
        "Empty message must be findable by variant ident"
    );
    assert!(
        !messages.iter().any(|m| m.name.as_deref() == Some("")),
        "empty-string message name must not appear"
    );
}

// Regression for #8: cross-enum discriminant collision resolved via message_name override
#[test]
fn test_cross_enum_collision_resolved_with_message_name() {
    // Two enums with different roles but the same variant identifier / serde rename.
    // The response variant uses #[asyncapi(message_name = "...")] to disambiguate.
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "message")]
    pub enum Operation {
        #[serde(rename = "get-info")]
        GetInfo { project_id: i64 },
    }

    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "message")]
    pub enum OperationResponse {
        #[serde(rename = "get-info")]
        #[asyncapi(message_name = "GetInfoResponse")]
        GetInfo { id: i64, label: String },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Collision Test", version = "1.0.0")]
    #[asyncapi_messages(Operation, OperationResponse)]
    struct CollisionApi;

    let spec = CollisionApi::asyncapi_spec();
    let messages = spec
        .components
        .as_ref()
        .and_then(|c| c.messages.as_ref())
        .expect("components.messages must be present");

    // Both messages must be present under distinct keys
    assert!(
        messages.contains_key("GetInfo"),
        "GetInfo (request) must be in components.messages"
    );
    assert!(
        messages.contains_key("GetInfoResponse"),
        "GetInfoResponse must be in components.messages"
    );
    assert_eq!(
        messages.len(),
        2,
        "both messages must survive — no silent overwrite"
    );

    // Payloads must be distinct (request has project_id, response has label)
    let req_json = serde_json::to_value(&messages["GetInfo"].payload).unwrap();
    let res_json = serde_json::to_value(&messages["GetInfoResponse"].payload).unwrap();
    assert!(
        req_json.pointer("/properties/project_id").is_some(),
        "GetInfo payload must have project_id"
    );
    assert!(
        res_json.pointer("/properties/label").is_some(),
        "GetInfoResponse payload must have label"
    );

    // Wire discriminant in both payloads must still be "get-info"
    assert_eq!(
        req_json
            .pointer("/properties/message/const")
            .and_then(|v| v.as_str()),
        Some("get-info"),
        "GetInfo discriminant must be 'get-info'"
    );
    assert_eq!(
        res_json
            .pointer("/properties/message/const")
            .and_then(|v| v.as_str()),
        Some("get-info"),
        "GetInfoResponse discriminant must be 'get-info'"
    );
}

// Regression for #8: message_name attribute is honoured for naming in components.messages
#[test]
fn test_message_name_override_attribute() {
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum Event {
        #[serde(rename = "editor-update")]
        #[asyncapi(message_name = "EditorUpdate", summary = "Editor state changed")]
        Update { content: String },
    }

    let names = Event::asyncapi_message_names();
    assert_eq!(names, vec!["EditorUpdate"]);

    let messages = Event::asyncapi_messages();
    let msg = &messages[0];
    assert_eq!(msg.name.as_deref(), Some("EditorUpdate"));
    assert_eq!(msg.summary.as_deref(), Some("Editor state changed"));

    // Wire discriminant in the payload must still be "editor-update"
    let payload_json = serde_json::to_value(&msg.payload).unwrap();
    assert_eq!(
        payload_json
            .pointer("/properties/type/const")
            .and_then(|v| v.as_str()),
        Some("editor-update")
    );
}

// ── Roundtrip deserialization ────────────────────────────────────────────────

// A spec with servers, channels, operations, and components must survive
// serialize → deserialize → re-serialize with all fields intact.
#[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
#[serde(tag = "type")]
enum RoundtripMsg {
    #[serde(rename = "ping")]
    #[asyncapi(summary = "Ping")]
    Ping { seq: u32 },
    #[serde(rename = "pong")]
    #[asyncapi(summary = "Pong")]
    Pong { seq: u32, latency_ms: u32 },
}

#[derive(AsyncApi)]
#[asyncapi(
    title = "Roundtrip API",
    version = "2.0.0",
    description = "Used for roundtrip tests"
)]
#[asyncapi_server(name = "prod", host = "ws.example.com", protocol = "wss")]
#[asyncapi_channel(name = "ping", address = "/ws/ping")]
// Two operations share channel = "ping" — clippy::duplicated_attributes is a false positive here
#[allow(clippy::duplicated_attributes)]
#[asyncapi_operation(name = "sendPing", action = "send", channel = "ping")]
#[asyncapi_operation(name = "receivePong", action = "receive", channel = "ping")]
#[asyncapi_messages(RoundtripMsg)]
struct RoundtripApi;

#[test]
fn test_full_spec_roundtrip() {
    use asyncapi_rust::AsyncApiSpec;

    let original = RoundtripApi::asyncapi_spec();

    // Serialize to JSON
    let json = serde_json::to_string_pretty(&original).expect("serialization failed");

    // Deserialize back
    let restored: AsyncApiSpec =
        serde_json::from_str(&json).expect("deserialization failed — JSON was:\n{json}");

    // Info survives
    assert_eq!(restored.info.title, "Roundtrip API");
    assert_eq!(restored.info.version, "2.0.0");
    assert_eq!(
        restored.info.description,
        Some("Used for roundtrip tests".to_string())
    );

    // Servers survive
    let servers = restored
        .servers
        .as_ref()
        .expect("servers must survive roundtrip");
    assert!(servers.contains_key("prod"), "prod server must survive");
    assert_eq!(servers["prod"].protocol, "wss");

    // Channels survive
    let channels = restored
        .channels
        .as_ref()
        .expect("channels must survive roundtrip");
    assert!(channels.contains_key("ping"));
    assert_eq!(channels["ping"].address, Some("/ws/ping".to_string()));

    // Operations survive with correct action
    let ops = restored
        .operations
        .as_ref()
        .expect("operations must survive roundtrip");
    assert_eq!(ops.len(), 2);
    assert!(matches!(
        ops["sendPing"].action,
        asyncapi_rust::OperationAction::Send
    ));
    assert!(matches!(
        ops["receivePong"].action,
        asyncapi_rust::OperationAction::Receive
    ));

    // Components.messages survive with payloads intact
    let msgs = restored
        .components
        .as_ref()
        .and_then(|c| c.messages.as_ref())
        .expect("components.messages must survive roundtrip");
    assert!(msgs.contains_key("Ping"), "Ping message must survive");
    assert!(msgs.contains_key("Pong"), "Pong message must survive");
    assert!(msgs["Ping"].payload.is_some(), "Ping payload must survive");
    assert!(msgs["Pong"].payload.is_some(), "Pong payload must survive");
    assert_eq!(msgs["Ping"].summary.as_deref(), Some("Ping"));

    // Re-serialize the restored spec — must produce valid JSON again
    let rejson = serde_json::to_string(&restored).expect("re-serialization failed");
    assert!(rejson.contains("Roundtrip API"));
    assert!(rejson.contains("wss"));
}

// ── Schema::Any ──────────────────────────────────────────────────────────────

#[test]
fn test_schema_any_roundtrip() {
    use asyncapi_rust::Schema;

    // Boolean JSON Schema values (true/false) are valid per the spec but are
    // not objects, so they fall through Reference and Object to Schema::Any.
    let true_schema: Schema =
        serde_json::from_value(serde_json::json!(true)).expect("true should deserialize");
    assert!(
        matches!(true_schema, Schema::Any(_)),
        "boolean true must deserialize as Schema::Any"
    );

    let false_schema: Schema =
        serde_json::from_value(serde_json::json!(false)).expect("false should deserialize");
    assert!(
        matches!(false_schema, Schema::Any(_)),
        "boolean false must deserialize as Schema::Any"
    );

    // Schema::Any round-trips: serialize back produces the original value
    let json_val = serde_json::to_value(&true_schema).unwrap();
    assert_eq!(json_val, serde_json::json!(true));

    // Numeric Schema::Any (also not a valid Object or Reference)
    let num_schema: Schema =
        serde_json::from_value(serde_json::json!(42)).expect("number should deserialize");
    assert!(
        matches!(num_schema, Schema::Any(_)),
        "number must deserialize as Schema::Any"
    );

    // Manually constructed Schema::Any serializes correctly
    let any = Schema::Any(serde_json::json!({"x-custom": "extension-only schema"}));
    let serialized = serde_json::to_value(&any).unwrap();
    assert_eq!(serialized["x-custom"], "extension-only schema");
}

#[test]
fn test_schema_any_in_generated_messages() {
    // Verifies the regression from #4: an enum with serde_json::Value fields
    // must produce Schema::Any (not panic) for the open-ended payload property.
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum MsgWithAny {
        #[serde(rename = "typed")]
        Typed { id: u32 },
        #[serde(rename = "open")]
        Open {
            #[serde(skip_serializing_if = "Option::is_none")]
            data: Option<serde_json::Value>,
        },
    }

    let messages = MsgWithAny::asyncapi_messages();
    assert_eq!(messages.len(), 2);

    let open_msg = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("Open"))
        .expect("Open message must exist");

    // The payload itself must be present and parseable
    assert!(open_msg.payload.is_some(), "Open payload must be present");

    // The payload schema's "data" property must be Schema::Any (open-ended)
    let payload_json = serde_json::to_value(&open_msg.payload).unwrap();
    let data_schema = payload_json.pointer("/properties/data");
    assert!(
        data_schema.is_some(),
        "data property must appear in payload schema"
    );
    // Deserialize the data property's schema — must not panic and must be Schema::Any
    if let Some(ds) = data_schema {
        let schema: asyncapi_rust::Schema = serde_json::from_value(ds.clone())
            .expect("data property schema must deserialize without panic");
        assert!(
            matches!(schema, asyncapi_rust::Schema::Any(_)),
            "serde_json::Value field must produce Schema::Any; got: {ds}"
        );
    }
}

// ── Untagged serde enums ─────────────────────────────────────────────────────

#[test]
fn test_untagged_enum() {
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(untagged)]
    pub enum UntaggedMsg {
        Number(i64),
        Text { content: String },
        Object { id: u32, label: String },
    }

    // Must not panic and must return one message per variant
    let names = UntaggedMsg::asyncapi_message_names();
    assert_eq!(names, vec!["Number", "Text", "Object"]);
    assert_eq!(UntaggedMsg::asyncapi_tag_field(), None);

    let messages = UntaggedMsg::asyncapi_messages();
    assert_eq!(messages.len(), 3);

    // With no tag, all messages fall back to the full schema (anyOf/oneOf union)
    // — not per-variant. Verify they have payloads and correct names.
    for msg in &messages {
        assert!(
            msg.payload.is_some(),
            "untagged variant '{}' must have a payload",
            msg.name.as_deref().unwrap_or("?")
        );
    }

    // Payloads should reflect the full union schema — each should contain
    // the oneOf or anyOf that schemars generates for untagged enums.
    let number_msg = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("Number"))
        .expect("Number message must exist");
    let payload_json = serde_json::to_value(&number_msg.payload).unwrap();
    // schemars generates oneOf or anyOf for untagged — either is valid
    let has_union = payload_json.get("oneOf").is_some() || payload_json.get("anyOf").is_some();
    assert!(
        has_union,
        "untagged enum payload should be a union schema; got: {payload_json}"
    );
}

// ── Adjacently-tagged serde enums ────────────────────────────────────────────

#[test]
fn test_adjacently_tagged_enum() {
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "kind", content = "payload")]
    pub enum AdjacentMsg {
        #[serde(rename = "ping")]
        Ping,
        #[serde(rename = "data")]
        Data { value: String, count: u32 },
    }

    // Must not panic
    let names = AdjacentMsg::asyncapi_message_names();
    assert_eq!(names, vec!["Ping", "Data"]);
    // Tag field is "kind" (the tag half; content is separate)
    assert_eq!(AdjacentMsg::asyncapi_tag_field(), Some("kind"));

    let messages = AdjacentMsg::asyncapi_messages();
    assert_eq!(messages.len(), 2);

    for msg in &messages {
        assert!(
            msg.payload.is_some(),
            "adjacently-tagged variant '{}' must have a payload",
            msg.name.as_deref().unwrap_or("?")
        );
    }

    // The "kind" discriminant must appear somewhere in each payload schema.
    // Whether it's per-variant or the full union depends on schemars' output
    // for adjacently-tagged enums — we don't assert a specific shape, just
    // that the schema is present and the discriminant value is represented.
    let ping = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("Ping"))
        .expect("Ping must exist");
    let data = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("Data"))
        .expect("Data must exist");

    let ping_json = serde_json::to_value(&ping.payload).unwrap();
    let data_json = serde_json::to_value(&data.payload).unwrap();

    // Both payloads must be non-null JSON objects
    assert!(ping_json.is_object() || ping_json.is_boolean());
    assert!(data_json.is_object() || data_json.is_boolean());

    // The wire discriminant value "ping" / "data" must appear somewhere in
    // the serialized payload schema (either as per-variant const or in the oneOf)
    let ping_str = serde_json::to_string(&ping_json).unwrap();
    let data_str = serde_json::to_string(&data_json).unwrap();
    assert!(
        ping_str.contains("ping"),
        "discriminant 'ping' must appear in Ping payload schema"
    );
    assert!(
        data_str.contains("data"),
        "discriminant 'data' must appear in Data payload schema"
    );
}

#[test]
fn test_channel_and_operation_descriptions_are_emitted() {
    // Regression from #24: `description` on #[asyncapi_channel] and
    // #[asyncapi_operation] was parsed into the meta structs and then dropped,
    // because neither model carried a description field.
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum DescMsg {
        Echo { text: String },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Desc API", version = "1.0.0")]
    #[asyncapi_channel(name = "chat", address = "/chat", description = "The chat channel")]
    #[asyncapi_operation(
        name = "sendChat",
        action = "send",
        channel = "chat",
        description = "Send a chat message",
        messages = [DescMsg]
    )]
    pub struct DescApi;

    let spec = DescApi::asyncapi_spec();

    let channel = spec.channels.as_ref().unwrap().get("chat").unwrap();
    assert_eq!(channel.description.as_deref(), Some("The chat channel"));

    let operation = spec.operations.as_ref().unwrap().get("sendChat").unwrap();
    assert_eq!(
        operation.description.as_deref(),
        Some("Send a chat message")
    );

    // And they must survive serialization under the spec-mandated key.
    let json = serde_json::to_value(&spec).unwrap();
    assert_eq!(json["channels"]["chat"]["description"], "The chat channel");
    assert_eq!(
        json["operations"]["sendChat"]["description"],
        "Send a chat message"
    );
}

#[test]
fn test_descriptions_omitted_when_absent() {
    // description is optional: no key at all rather than a null.
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum NoDescMsg {
        Ping { n: u32 },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "No Desc API", version = "1.0.0")]
    #[asyncapi_channel(name = "plain", address = "/plain")]
    #[asyncapi_operation(name = "sendPlain", action = "send", channel = "plain", messages = [NoDescMsg])]
    pub struct NoDescApi;

    let json = serde_json::to_value(NoDescApi::asyncapi_spec()).unwrap();
    assert!(json["channels"]["plain"].get("description").is_none());
    assert!(json["operations"]["sendPlain"].get("description").is_none());
}

#[test]
fn test_operation_reply_is_emitted() {
    // #20: request/reply operations describe where the answer goes.
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum AskMsg {
        Ask { q: String },
    }

    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum AnswerMsg {
        Answer { a: String },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Reply API", version = "1.0.0")]
    #[asyncapi_channel(name = "ask", address = "/ask")]
    #[asyncapi_channel(name = "answers", address = "/answers")]
    #[asyncapi_operation(
        name = "askQuestion",
        action = "send",
        channel = "ask",
        messages = [AskMsg],
        reply(
            channel = "answers",
            address(location = "$message.header#/replyTo", description = "Where to answer"),
            messages = [AnswerMsg]
        )
    )]
    pub struct ReplyApi;

    let json = serde_json::to_value(ReplyApi::asyncapi_spec()).unwrap();
    let reply = &json["operations"]["askQuestion"]["reply"];

    assert_eq!(reply["channel"]["$ref"], "#/channels/answers");
    assert_eq!(reply["address"]["location"], "$message.header#/replyTo");
    assert_eq!(reply["address"]["description"], "Where to answer");
    assert_eq!(
        reply["messages"][0]["$ref"],
        "#/channels/answers/messages/Answer"
    );

    // Every ref the reply emits must resolve: the reply message has to be on
    // the reply channel, and in components.
    assert_eq!(
        json["channels"]["answers"]["messages"]["Answer"]["$ref"],
        "#/components/messages/Answer"
    );
    assert!(json["components"]["messages"]["Answer"].is_object());
}

#[test]
fn test_operation_reply_address_only() {
    // A reply may give only a runtime address, with no channel and no messages.
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum PingMsg {
        Ping { n: u32 },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Addr API", version = "1.0.0")]
    #[asyncapi_channel(name = "ping", address = "/ping")]
    #[asyncapi_operation(
        name = "sendPing",
        action = "send",
        channel = "ping",
        messages = [PingMsg],
        reply(address(location = "$message.header#/replyTo"))
    )]
    pub struct AddrApi;

    let json = serde_json::to_value(AddrApi::asyncapi_spec()).unwrap();
    let reply = &json["operations"]["sendPing"]["reply"];

    assert_eq!(reply["address"]["location"], "$message.header#/replyTo");
    assert!(reply.get("channel").is_none());
    assert!(reply.get("messages").is_none());
    // An address with no description omits the key entirely.
    assert!(reply["address"].get("description").is_none());
}

#[test]
fn test_operation_without_reply_omits_key() {
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum PlainMsg {
        Tick { n: u32 },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Plain API", version = "1.0.0")]
    #[asyncapi_channel(name = "ticks", address = "/ticks")]
    #[asyncapi_operation(name = "sendTick", action = "send", channel = "ticks", messages = [PlainMsg])]
    pub struct PlainApi;

    let json = serde_json::to_value(PlainApi::asyncapi_spec()).unwrap();
    assert!(json["operations"]["sendTick"].get("reply").is_none());
}

#[test]
fn test_newtype_variant_keeps_tag_discriminant() {
    // #18: an internally-tagged newtype variant is emitted by schemars as a
    // $ref plus sibling properties carrying the tag. The untagged `Schema`
    // enum used to match `Reference` first and drop those siblings, so the
    // published payload schema no longer described what serde emits.
    #[derive(Serialize, Deserialize, JsonSchema)]
    pub struct JoinPayload {
        pub username: String,
        pub room: String,
    }

    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum Mixed {
        #[serde(rename = "chat")]
        Chat { text: String },
        #[serde(rename = "user.join")]
        UserJoin(JoinPayload),
    }

    let messages = Mixed::asyncapi_messages();
    let join = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("UserJoin"))
        .expect("UserJoin message");

    let payload = serde_json::to_value(&join.payload).unwrap();

    // The discriminant must survive...
    assert_eq!(
        payload["properties"]["type"]["const"], "user.join",
        "newtype variant lost its tag discriminant: {payload}"
    );
    assert_eq!(payload["required"][0], "type");
    // ...alongside the reference to the inner type's schema.
    assert_eq!(payload["$ref"], "#/components/schemas/JoinPayload");

    // The struct-like variant is unaffected.
    let chat = messages
        .iter()
        .find(|m| m.name.as_deref() == Some("Chat"))
        .expect("Chat message");
    let chat_payload = serde_json::to_value(&chat.payload).unwrap();
    assert_eq!(chat_payload["properties"]["type"]["const"], "chat");

    // And the schema still describes the value serde actually produces.
    let wire = serde_json::to_value(Mixed::UserJoin(JoinPayload {
        username: "ada".to_string(),
        room: "lounge".to_string(),
    }))
    .unwrap();
    assert_eq!(wire["type"], "user.join");
}

#[test]
fn test_bare_ref_still_deserializes_as_reference() {
    use asyncapi_rust::Schema;

    // The narrowed impl must still recognise a lone $ref.
    let bare: Schema =
        serde_json::from_value(serde_json::json!({"$ref": "#/components/schemas/Foo"})).unwrap();
    assert!(
        matches!(bare, Schema::Reference { ref reference } if reference == "#/components/schemas/Foo"),
        "bare $ref should be Schema::Reference, got {bare:?}"
    );
    // Round-trips unchanged.
    assert_eq!(
        serde_json::to_value(&bare).unwrap(),
        serde_json::json!({"$ref": "#/components/schemas/Foo"})
    );

    // A $ref with siblings keeps everything.
    let with_siblings: Schema = serde_json::from_value(serde_json::json!({
        "$ref": "#/components/schemas/Foo",
        "description": "annotated reference"
    }))
    .unwrap();
    let round_tripped = serde_json::to_value(&with_siblings).unwrap();
    assert_eq!(round_tripped["$ref"], "#/components/schemas/Foo");
    assert_eq!(round_tripped["description"], "annotated reference");
}

#[test]
fn test_tags_are_declared_and_referenced() {
    // #16: tags are declared once with #[asyncapi_tag(...)] and referenced by
    // name from info, servers, channels, operations, and messages.
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum TaggedMsg {
        #[asyncapi(summary = "Chat", tags = ["chat"])]
        Chat { text: String },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Tagged API", version = "1.0.0", tags = ["public"])]
    #[asyncapi_tag(name = "public", description = "Stable, public surface")]
    #[asyncapi_tag(name = "chat", description = "Chat room messaging")]
    #[asyncapi_server(name = "prod", host = "api.example.com", protocol = "wss", tags = ["public"])]
    #[asyncapi_channel(name = "chat", address = "/chat", tags = ["chat"])]
    #[asyncapi_operation(
        name = "sendChat",
        action = "send",
        channel = "chat",
        messages = [TaggedMsg],
        tags = ["chat", "public"]
    )]
    pub struct TaggedApi;

    let json = serde_json::to_value(TaggedApi::asyncapi_spec()).unwrap();

    // Definitions land in components.tags, in declaration order.
    let tags = &json["components"]["tags"];
    assert_eq!(tags["public"]["name"], "public");
    assert_eq!(tags["public"]["description"], "Stable, public surface");
    assert_eq!(tags["chat"]["description"], "Chat room messaging");

    // All five sites reference them rather than inlining.
    assert_eq!(json["info"]["tags"][0]["$ref"], "#/components/tags/public");
    assert_eq!(
        json["servers"]["prod"]["tags"][0]["$ref"],
        "#/components/tags/public"
    );
    assert_eq!(
        json["channels"]["chat"]["tags"][0]["$ref"],
        "#/components/tags/chat"
    );
    assert_eq!(
        json["operations"]["sendChat"]["tags"][0]["$ref"],
        "#/components/tags/chat"
    );
    assert_eq!(
        json["operations"]["sendChat"]["tags"][1]["$ref"],
        "#/components/tags/public"
    );
    assert_eq!(
        json["components"]["messages"]["Chat"]["tags"][0]["$ref"],
        "#/components/tags/chat"
    );
}

#[test]
fn test_untagged_document_omits_tag_keys() {
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum PlainTagMsg {
        Ping { n: u32 },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Plain API", version = "1.0.0")]
    #[asyncapi_channel(name = "ping", address = "/ping")]
    #[asyncapi_operation(name = "sendPing", action = "send", channel = "ping", messages = [PlainTagMsg])]
    pub struct PlainTagApi;

    let json = serde_json::to_value(PlainTagApi::asyncapi_spec()).unwrap();
    assert!(json["info"].get("tags").is_none());
    assert!(json["channels"]["ping"].get("tags").is_none());
    assert!(json["operations"]["sendPing"].get("tags").is_none());
    assert!(json["components"].get("tags").is_none());
}

#[test]
fn test_tags_only_document_still_emits_components() {
    // A document with tags but no message types must still get a components
    // section, or every tag $ref would dangle.
    #[derive(AsyncApi)]
    #[asyncapi(title = "Tags Only", version = "1.0.0", tags = ["public"])]
    #[asyncapi_tag(name = "public", description = "Public surface")]
    pub struct TagsOnlyApi;

    let json = serde_json::to_value(TagsOnlyApi::asyncapi_spec()).unwrap();
    assert_eq!(json["components"]["tags"]["public"]["name"], "public");
    assert!(json["components"].get("messages").is_none());
}

#[test]
fn test_channel_and_operation_titles_and_summaries() {
    #[derive(AsyncApi)]
    #[asyncapi(title = "Chat API", version = "1.0.0")]
    #[asyncapi_channel(
        name = "chat",
        address = "/ws/chat",
        title = "Chat",
        summary = "Every room's messages"
    )]
    #[asyncapi_operation(
        name = "sendMessage",
        action = "send",
        channel = "chat",
        title = "Send a message",
        summary = "Post to a room"
    )]
    struct ChatApi;

    let json = serde_json::to_value(ChatApi::asyncapi_spec()).unwrap();
    assert_eq!(json["channels"]["chat"]["title"], "Chat");
    assert_eq!(json["channels"]["chat"]["summary"], "Every room's messages");
    assert_eq!(json["operations"]["sendMessage"]["title"], "Send a message");
    assert_eq!(
        json["operations"]["sendMessage"]["summary"],
        "Post to a room"
    );
    assert!(json["channels"]["chat"].get("description").is_none());
}

#[test]
fn test_specification_extensions_on_every_attribute() {
    // #13: `extensions(...)` puts `x-` fields on each object the derives emit.
    const MAX_ROOMS: u32 = 50;

    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum ExtMsg {
        #[asyncapi(extensions("x-deprecated-in" = "2.0", "x-sample" = { "type": "Ping" }))]
        Ping,
        Pong,
    }

    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[asyncapi(extensions("x-struct" = true))]
    pub struct ExtReply {
        ok: bool,
    }

    #[derive(AsyncApi)]
    #[asyncapi(
        title = "Ext API",
        version = "1.0.0",
        extensions("x-root" = "doc", "x-limits" = { "rooms": MAX_ROOMS, "burst": [1, 2] }),
        info_extensions("x-logo" = { "url": "https://example.com/logo.png" })
    )]
    #[asyncapi_tag(name = "chat", extensions("x-tag" = 1))]
    #[asyncapi_server(
        name = "prod",
        host = "chat.example.com",
        protocol = "wss",
        variable(name = "region", default = "us", extensions("x-var" = "v")),
        extensions("x-server" = null)
    )]
    #[asyncapi_channel(
        name = "chat",
        address = "/chat/{room}",
        parameter(name = "room", extensions("x-param" = -1)),
        extensions("x-channel" = 2.5)
    )]
    #[asyncapi_channel(name = "replies", address = "/replies")]
    #[asyncapi_operation(
        name = "send",
        action = "send",
        channel = "chat",
        messages = [ExtMsg],
        reply(
            channel = "replies",
            address(location = "$message.header#/replyTo", extensions("x-address" = "a")),
            messages = [ExtReply],
            extensions("x-reply" = "r")
        ),
        extensions("x-operation" = ["a", "b"])
    )]
    struct ExtApi;

    let json = serde_json::to_value(ExtApi::asyncapi_spec()).unwrap();

    assert_eq!(json["x-root"], "doc");
    assert_eq!(
        json["x-limits"],
        serde_json::json!({ "rooms": 50, "burst": [1, 2] })
    );
    assert_eq!(
        json["info"]["x-logo"]["url"],
        "https://example.com/logo.png"
    );
    assert_eq!(json["components"]["tags"]["chat"]["x-tag"], 1);
    assert_eq!(json["servers"]["prod"]["x-server"], serde_json::Value::Null);
    assert!(json["servers"]["prod"].get("x-server").is_some());
    assert_eq!(json["servers"]["prod"]["variables"]["region"]["x-var"], "v");
    assert_eq!(json["channels"]["chat"]["x-channel"], 2.5);
    assert_eq!(
        json["channels"]["chat"]["parameters"]["room"]["x-param"],
        -1
    );
    assert!(json["channels"]["replies"].get("x-channel").is_none());

    let op = &json["operations"]["send"];
    assert_eq!(op["x-operation"], serde_json::json!(["a", "b"]));
    assert_eq!(op["reply"]["x-reply"], "r");
    assert_eq!(op["reply"]["address"]["x-address"], "a");

    let messages = &json["components"]["messages"];
    assert_eq!(messages["Ping"]["x-deprecated-in"], "2.0");
    assert_eq!(messages["Ping"]["x-sample"]["type"], "Ping");
    assert!(messages["Pong"].get("x-deprecated-in").is_none());
    assert_eq!(messages["ExtReply"]["x-struct"], true);

    // Unset extensions add nothing to the document
    assert!(
        json["channels"]["replies"]
            .as_object()
            .unwrap()
            .keys()
            .all(|key| !key.starts_with("x-"))
    );
}

#[test]
fn test_specification_extensions_serde_keeps_only_x_keys() {
    use asyncapi_rust::Channel;

    // Deserializing: x- keys are collected, unknown non-x keys are dropped
    let channel: Channel = serde_json::from_value(serde_json::json!({
        "address": "/chat",
        "x-owner": "chat-team",
        "x-limits": { "rate": 10 },
        "notInTheSpec": true
    }))
    .unwrap();
    assert_eq!(channel.address.as_deref(), Some("/chat"));
    assert_eq!(channel.extensions.len(), 2);
    assert_eq!(channel.extensions["x-owner"], "chat-team");
    assert!(!channel.extensions.contains_key("notInTheSpec"));

    // Serializing: a non-x key set in code is skipped rather than colliding
    // with a real field
    let mut channel = channel;
    channel
        .extensions
        .insert("address".to_string(), serde_json::json!("/shadowed"));
    let json = serde_json::to_value(&channel).unwrap();
    assert_eq!(json["address"], "/chat");
    assert_eq!(json["x-owner"], "chat-team");

    // Round trip of a whole document keeps extensions at every level
    let spec: asyncapi_rust::AsyncApiSpec = serde_json::from_value(serde_json::json!({
        "asyncapi": "3.0.0",
        "x-root": 1,
        "info": { "title": "T", "version": "1", "x-info": 2 },
        "channels": { "c": { "address": "/c", "x-c": 3 } }
    }))
    .unwrap();
    let back = serde_json::to_value(&spec).unwrap();
    assert_eq!(back["x-root"], 1);
    assert_eq!(back["info"]["x-info"], 2);
    assert_eq!(back["channels"]["c"]["x-c"], 3);
}

#[test]
fn test_security_schemes() {
    // #19: schemes are declared once, land in components.securitySchemes, and
    // servers and operations reference them.
    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum SecMsg {
        Post { text: String },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Secure API", version = "1.0.0")]
    #[asyncapi_security_scheme(
        name = "apiKey",
        type = "httpApiKey",
        param_name = "X-API-Key",
        in = "header",
        description = "Key issued per client"
    )]
    #[asyncapi_security_scheme(
        name = "bearer",
        type = "http",
        scheme = "bearer",
        bearer_format = "JWT"
    )]
    #[asyncapi_security_scheme(
        name = "oauth",
        type = "oauth2",
        flows(
            client_credentials(
                token_url = "https://auth.example.com/token",
                available_scopes("chat:read" = "Read messages", "chat:write" = "Post messages")
            ),
            extensions("x-flows" = 1)
        ),
        scopes = ["chat:write"],
        extensions("x-provider" = "example")
    )]
    #[asyncapi_security_scheme(name = "cert", type = "X509")]
    #[asyncapi_server(
        name = "prod",
        host = "chat.example.com",
        protocol = "wss",
        security = ["apiKey", "bearer"]
    )]
    #[asyncapi_channel(name = "chat", address = "/chat")]
    #[asyncapi_operation(
        name = "post",
        action = "send",
        channel = "chat",
        messages = [SecMsg],
        security = ["oauth"]
    )]
    #[asyncapi_operation(name = "read", action = "receive", channel = "chat", messages = [SecMsg])]
    struct SecureApi;

    let json = serde_json::to_value(SecureApi::asyncapi_spec()).unwrap();
    let schemes = &json["components"]["securitySchemes"];

    assert_eq!(
        schemes["apiKey"],
        serde_json::json!({
            "type": "httpApiKey",
            "description": "Key issued per client",
            "name": "X-API-Key",
            "in": "header"
        })
    );
    assert_eq!(
        schemes["bearer"],
        serde_json::json!({ "type": "http", "scheme": "bearer", "bearerFormat": "JWT" })
    );
    assert_eq!(schemes["cert"], serde_json::json!({ "type": "X509" }));

    let oauth = &schemes["oauth"];
    assert_eq!(oauth["type"], "oauth2");
    assert_eq!(oauth["scopes"], serde_json::json!(["chat:write"]));
    assert_eq!(oauth["x-provider"], "example");
    assert_eq!(oauth["flows"]["x-flows"], 1);
    let flow = &oauth["flows"]["clientCredentials"];
    assert_eq!(flow["tokenUrl"], "https://auth.example.com/token");
    assert_eq!(flow["availableScopes"]["chat:read"], "Read messages");
    assert!(flow.get("authorizationUrl").is_none());
    assert!(oauth["flows"].get("implicit").is_none());

    assert_eq!(
        json["servers"]["prod"]["security"],
        serde_json::json!([
            { "$ref": "#/components/securitySchemes/apiKey" },
            { "$ref": "#/components/securitySchemes/bearer" }
        ])
    );
    assert_eq!(
        json["operations"]["post"]["security"],
        serde_json::json!([{ "$ref": "#/components/securitySchemes/oauth" }])
    );
    assert!(json["operations"]["read"].get("security").is_none());
}

#[test]
fn test_security_schemes_only_still_emit_components() {
    #[derive(AsyncApi)]
    #[asyncapi(title = "Schemes Only", version = "1.0.0")]
    #[asyncapi_security_scheme(name = "user", type = "userPassword")]
    struct SchemesOnlyApi;

    let json = serde_json::to_value(SchemesOnlyApi::asyncapi_spec()).unwrap();
    assert_eq!(
        json["components"]["securitySchemes"]["user"]["type"],
        "userPassword"
    );
    assert!(json["components"].get("messages").is_none());
}

#[test]
fn test_security_schemes_round_trip() {
    use asyncapi_rust::{AsyncApiSpec, SecuritySchemeRef, SecuritySchemeType};

    let doc = serde_json::json!({
        "asyncapi": "3.0.0",
        "info": { "title": "T", "version": "1" },
        "operations": {
            "op": {
                "action": "send",
                "channel": { "$ref": "#/channels/c" },
                "security": [
                    { "$ref": "#/components/securitySchemes/oauth" },
                    { "type": "scramSha512", "description": "inline" }
                ]
            }
        },
        "components": {
            "securitySchemes": {
                "oauth": {
                    "type": "oauth2",
                    "flows": {
                        "implicit": {
                            "authorizationUrl": "https://a",
                            "availableScopes": { "r": "read" }
                        }
                    }
                }
            }
        }
    });

    let spec: AsyncApiSpec = serde_json::from_value(doc.clone()).unwrap();
    let security = spec.operations.as_ref().unwrap()["op"]
        .security
        .as_ref()
        .unwrap();
    assert!(matches!(security[0], SecuritySchemeRef::Reference { .. }));
    match &security[1] {
        SecuritySchemeRef::Inline(scheme) => {
            assert_eq!(scheme.scheme_type, SecuritySchemeType::ScramSha512)
        }
        other => panic!("expected an inline scheme, got {other:?}"),
    }

    let back = serde_json::to_value(&spec).unwrap();
    assert_eq!(
        back["operations"]["op"]["security"],
        doc["operations"]["op"]["security"]
    );
    assert_eq!(
        back["components"]["securitySchemes"],
        doc["components"]["securitySchemes"]
    );
}

mod message_headers {
    use super::*;

    #[derive(Serialize, Deserialize, JsonSchema)]
    pub struct Trace {
        pub span: String,
    }

    #[derive(Serialize, Deserialize, JsonSchema)]
    #[serde(rename_all = "camelCase")]
    pub struct Headers {
        pub correlation_id: String,
        pub trace: Trace,
    }

    #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
    #[serde(tag = "type")]
    pub enum Event {
        #[asyncapi(
            headers = Headers,
            correlation_id(
                location = "$message.header#/correlationId",
                description = "Request ID",
                extensions("x-generated" = true)
            )
        )]
        Asked {
            text: String,
        },
        #[asyncapi(headers = std::collections::HashMap<String, String>)]
        Answered {
            text: String,
        },
        Plain {
            text: String,
        },
    }

    #[derive(AsyncApi)]
    #[asyncapi(title = "Headers", version = "1.0.0")]
    #[asyncapi_messages(Event)]
    struct HeadersApi;

    #[test]
    fn test_headers_and_correlation_id_are_emitted_per_message() {
        let json = serde_json::to_value(HeadersApi::asyncapi_spec()).unwrap();
        let messages = &json["components"]["messages"];

        let asked = &messages["Asked"];
        assert_eq!(asked["headers"]["type"], "object");
        assert_eq!(
            asked["headers"]["properties"]["correlationId"]["type"],
            "string"
        );
        assert_eq!(
            asked["correlationId"],
            serde_json::json!({
                "location": "$message.header#/correlationId",
                "description": "Request ID",
                "x-generated": true
            })
        );
        // Headers must not leak into the payload
        assert!(
            asked["payload"]["properties"]
                .get("correlationId")
                .is_none()
        );

        let answered = &messages["Answered"];
        assert_eq!(
            answered["headers"]["additionalProperties"]["type"],
            "string"
        );
        assert!(answered.get("correlationId").is_none());

        let plain = messages["Plain"].as_object().unwrap();
        assert!(!plain.contains_key("headers") && !plain.contains_key("correlationId"));
    }

    #[test]
    fn test_header_definitions_are_hoisted_into_components() {
        let json = serde_json::to_value(HeadersApi::asyncapi_spec()).unwrap();
        let headers = &json["components"]["messages"]["Asked"]["headers"];

        assert_eq!(
            headers["properties"]["trace"]["$ref"],
            "#/components/schemas/Trace"
        );
        assert!(headers.get("$defs").is_none() && headers.get("$schema").is_none());
        assert_eq!(
            json["components"]["schemas"]["Trace"]["properties"]["span"]["type"],
            "string"
        );
    }

    #[test]
    #[should_panic(expected = "message headers must be a map of key-value pairs")]
    fn test_non_map_headers_panic() {
        #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
        #[asyncapi(headers = String)]
        struct BadHeaders {
            text: String,
        }

        BadHeaders::asyncapi_messages();
    }

    #[test]
    fn test_correlation_id_round_trip() {
        use asyncapi_rust::{CorrelationIdRef, Message};

        let inline = serde_json::json!({
            "headers": { "type": "object" },
            "correlationId": { "location": "$message.payload#/id" }
        });
        let message: Message = serde_json::from_value(inline.clone()).unwrap();
        assert!(matches!(
            message.correlation_id,
            Some(CorrelationIdRef::Inline(_))
        ));
        assert_eq!(serde_json::to_value(&message).unwrap(), inline);

        let reference = serde_json::json!({
            "correlationId": { "$ref": "#/components/correlationIds/default" }
        });
        let message: Message = serde_json::from_value(reference.clone()).unwrap();
        assert!(matches!(
            message.correlation_id,
            Some(CorrelationIdRef::Reference { .. })
        ));
        assert_eq!(serde_json::to_value(&message).unwrap(), reference);
    }
}
