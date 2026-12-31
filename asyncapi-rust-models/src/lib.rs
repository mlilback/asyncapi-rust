//! Runtime data structures for AsyncAPI 3.0 specifications
//!
//! This crate provides Rust types that represent [AsyncAPI 3.0](https://www.asyncapi.com/docs/reference/specification/v3.0.0)
//! specification objects. These types are used by the proc macros to generate
//! specifications at compile time and can also be constructed manually.
//!
//! ## Overview
//!
//! The main types mirror the AsyncAPI 3.0 specification structure:
//!
//! - [`AsyncApiSpec`] - Root specification object
//! - [`Info`] - General API information
//! - [`Server`] - Server connection details
//! - [`Channel`] - Communication channels
//! - [`Operation`] - Send/receive operations
//! - [`Message`] - Message definitions
//! - [`Schema`] - JSON Schema definitions
//! - [`Components`] - Reusable components
//!
//! ## Serialization
//!
//! All types implement [`serde::Serialize`] and [`serde::Deserialize`] for JSON
//! serialization, following the AsyncAPI 3.0 specification's JSON Schema.
//!
//! ## Example
//!
//! ```rust
//! use asyncapi_rust_models::*;
//! use indexmap::IndexMap;
//!
//! // Create a simple AsyncAPI specification
//! let spec = AsyncApiSpec {
//!     asyncapi: "3.0.0".to_string(),
//!     info: Info {
//!         title: "My API".to_string(),
//!         version: "1.0.0".to_string(),
//!         description: Some("A simple API".to_string()),
//!         ..Default::default()
//!     },
//!     servers: None,
//!     channels: None,
//!     operations: None,
//!     components: None,
//!     ..Default::default()
//! };
//!
//! // Serialize to JSON
//! let json = serde_json::to_string_pretty(&spec).unwrap();
//! ```

#![deny(missing_docs)]
#![warn(clippy::all)]

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// Serde helpers for the `extensions` field carried by spec objects.
///
/// The field is flattened into its parent object, so on input it would
/// otherwise collect every key the struct doesn't name. Both directions keep
/// only `x-` keys, which is all the spec permits there.
mod extensions {
    use indexmap::IndexMap;
    use serde::{Deserialize, Deserializer, Serializer};

    fn is_extension(key: &str) -> bool {
        key.starts_with("x-")
    }

    pub fn serialize<S: Serializer>(
        map: &IndexMap<String, serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_map(map.iter().filter(|(key, _)| is_extension(key)))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<IndexMap<String, serde_json::Value>, D::Error> {
        let mut map = IndexMap::<String, serde_json::Value>::deserialize(deserializer)?;
        map.retain(|key, _| is_extension(key));
        Ok(map)
    }
}

/// AsyncAPI 3.0 Specification
///
/// Root document object representing a complete AsyncAPI specification.
///
/// This is the top-level object that contains all information about an API,
/// including servers, channels, operations, and reusable components.
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::*;
///
/// let spec = AsyncApiSpec {
///     asyncapi: "3.0.0".to_string(),
///     info: Info {
///         title: "My WebSocket API".to_string(),
///         version: "1.0.0".to_string(),
///         description: Some("Real-time messaging API".to_string()),
///         ..Default::default()
///     },
///     servers: None,
///     channels: None,
///     operations: None,
///     components: None,
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsyncApiSpec {
    /// AsyncAPI version (e.g., "3.0.0")
    pub asyncapi: String,

    /// General information about the API
    pub info: Info,

    /// Server connection details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub servers: Option<IndexMap<String, Server>>,

    /// Available channels (communication paths)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<IndexMap<String, Channel>>,

    /// Operations (send/receive)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operations: Option<IndexMap<String, Operation>>,

    /// Reusable components (messages, schemas, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Components>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// API information object
///
/// Contains general metadata about the API such as title, version, and description.
/// This information is displayed in documentation tools and helps users understand
/// the purpose and version of the API.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Info {
    /// API title
    ///
    /// A human-readable name for the API (e.g., "Chat WebSocket API")
    pub title: String,

    /// API version
    ///
    /// The version of the API (e.g., "1.0.0"). Should follow semantic versioning.
    pub version: String,

    /// API description
    ///
    /// A longer description of the API's purpose and functionality (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Tags categorizing the document as a whole
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub tags: Option<Vec<TagRef>>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Server connection information
///
/// Defines connection details for a server that hosts the API. Multiple servers
/// can be defined to support different environments (production, staging, development).
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{Server, ServerVariable};
/// use indexmap::IndexMap;
///
/// let mut variables = IndexMap::new();
/// variables.insert("userId".to_string(), ServerVariable {
///     description: Some("User ID for connection".to_string()),
///     default: None,
///     enum_values: None,
///     examples: Some(vec!["12".to_string(), "13".to_string()]),
///     ..Default::default()
/// });
///
/// let server = Server {
///     host: "chat.example.com:443".to_string(),
///     protocol: "wss".to_string(),
///     pathname: Some("/api/ws/{userId}".to_string()),
///     description: Some("Production WebSocket server".to_string()),
///     variables: Some(variables),
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Server {
    /// Server URL or host
    ///
    /// The hostname or URL where the server is hosted. May include port number.
    /// Examples: "localhost:8080", "api.example.com", "ws.example.com:443"
    pub host: String,

    /// Protocol (e.g., "wss", "ws", "grpc")
    ///
    /// The protocol used to communicate with the server.
    /// Common values: "ws" (WebSocket), "wss" (WebSocket Secure), "grpc", "mqtt"
    pub protocol: String,

    /// Optional pathname for the server URL
    ///
    /// The pathname to append to the host. Can contain variables in curly braces (e.g., "/api/ws/{userId}")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pathname: Option<String>,

    /// Server description
    ///
    /// An optional human-readable description of the server's purpose or environment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Server variables
    ///
    /// A map of variable name to ServerVariable definition for variables used in the pathname
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<IndexMap<String, ServerVariable>>,

    /// Protocol specific bindings.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub bindings: Option<ServerBindings>,

    /// Tags categorizing this server
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub tags: Option<Vec<TagRef>>,

    /// Security schemes that can be used to connect to this server
    ///
    /// These are alternatives: satisfying any one of them authorizes a
    /// connection.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub security: Option<Vec<SecuritySchemeRef>>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Protocol specific server bindings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerBindings {
    /// Mqtt protocol specific bindings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mqtt: Option<MqttServerBindings>,
}

/// Mqtt last will structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MqttLastWill {
    /// The topic where the Last Will and Testament message will be sent.
    pub topic: String,

    /// Defines how hard the broker/client will try to ensure that the Last Will and Testament message is received. Its value MUST be either 0, 1 or 2.
    pub qos: u8,

    /// Last Will message.
    pub message: String,

    /// Whether the broker should retain the Last Will and Testament message or not.
    pub retain: bool,
}

/// Represents mqtt binding properties which can be either a number or a json schema like sessionExpiryInterval or maximumPacketSize
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MqttBindingNumValue {
    /// The value variant
    Value(u32),
    /// The schema variant
    Schema(Schema),
}

/// Mqtt server binding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MqttServerBindings {
    /// The client identifier.
    #[serde(skip_serializing_if = "Option::is_none", rename = "clientId")]
    pub client_id: Option<String>,

    /// Whether to create a persistent connection or not. When false,
    /// the connection will be persistent. This is called clean start in MQTTv5.
    #[serde(skip_serializing_if = "Option::is_none", rename = "cleanSession")]
    pub clean_session: Option<bool>,

    /// Last Will and Testament configuration. topic, qos, message and retain are properties of this object as shown below.
    #[serde(skip_serializing_if = "Option::is_none", rename = "lastWill")]
    pub last_will: Option<MqttLastWill>,

    /// Interval in seconds of the longest period of time the broker and the client can endure without sending a message.
    #[serde(skip_serializing_if = "Option::is_none", rename = "keepAlive")]
    pub keep_alive: Option<u32>,

    /// Interval in seconds or a Schema Object containing the definition of the interval. The broker maintains a session for a disconnected client until this interval expires.
    #[serde(
        skip_serializing_if = "Option::is_none",
        rename = "sessionExpiryInterval"
    )]
    pub session_expiry_interval: Option<MqttBindingNumValue>,

    /// Number of bytes or a Schema Object representing the maximum packet size the client is willing to accept.
    #[serde(skip_serializing_if = "Option::is_none", rename = "maximumPacketSize")]
    pub max_packet_size: Option<MqttBindingNumValue>,

    /// The version of this binding. If omitted, "latest" MUST be assumed.
    #[serde(skip_serializing_if = "Option::is_none", rename = "bindingVersion")]
    pub binding_version: Option<String>,
}

/// Server variable definition
///
/// Defines a variable that can be used in the server pathname. Variables are
/// substituted at runtime with actual values.
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::ServerVariable;
///
/// let user_id_var = ServerVariable {
///     description: Some("Authenticated user ID".to_string()),
///     default: None,
///     enum_values: None,
///     examples: Some(vec!["12".to_string(), "13".to_string()]),
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServerVariable {
    /// Variable description
    ///
    /// Human-readable description of what this variable represents
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Default value
    ///
    /// The default value to use if no value is provided
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,

    /// Enumeration of allowed values
    ///
    /// If specified, only these values are valid for this variable
    #[serde(rename = "enum", skip_serializing_if = "Option::is_none")]
    pub enum_values: Option<Vec<String>>,

    /// Example values
    ///
    /// A list of example values for documentation purposes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub examples: Option<Vec<String>>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Communication channel
///
/// Represents a communication path through which messages are exchanged.
/// Channels define where messages are sent and received (e.g., WebSocket endpoints,
/// message queue topics, gRPC methods).
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{Channel, Parameter};
/// use indexmap::IndexMap;
///
/// let mut parameters = IndexMap::new();
/// parameters.insert("userId".to_string(), Parameter {
///     description: Some("User ID for this WebSocket connection".to_string()),
///     default: None,
///     enum_values: None,
///     examples: Some(vec!["42".to_string(), "100".to_string()]),
///     location: None,
///     ..Default::default()
/// });
///
/// let channel = Channel {
///     address: Some("/ws/chat/{userId}".to_string()),
///     title: None,
///     summary: Some("A user's chat".to_string()),
///     description: Some("Messages for one user".to_string()),
///     messages: None,
///     parameters: Some(parameters),
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Channel {
    /// Channel address/path
    ///
    /// The location where this channel is available. For WebSocket, this is typically
    /// the WebSocket path (e.g., "/ws/chat"). For other protocols, this could be a
    /// topic name, queue name, or method path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,

    /// Channel title
    ///
    /// A human-friendly title for the channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// Channel summary
    ///
    /// A short summary of the channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,

    /// Messages available on this channel
    ///
    /// A map of message identifiers to message definitions or references.
    /// Messages define the structure of data that flows through this channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<IndexMap<String, MessageRef>>,

    /// Channel parameters
    ///
    /// A map of parameter names to their schema definitions for variables used in the address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<IndexMap<String, Parameter>>,

    /// Human-readable description of this channel
    ///
    /// Explains what the channel is for. CommonMark syntax may be used for rich text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Tags categorizing this channel
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub tags: Option<Vec<TagRef>>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Channel parameter definition
///
/// Defines a parameter that can be used in the channel address, following the
/// [AsyncAPI 3.0 Parameter Object](https://www.asyncapi.com/docs/reference/specification/v3.0.0#parameterObject).
///
/// Note: AsyncAPI 3.0 removed the `schema` property from Parameter (present in 2.x).
/// Parameters now use `description`, `default`, `enum`, `examples`, and `location`.
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::Parameter;
///
/// let user_id_param = Parameter {
///     description: Some("User ID for this WebSocket connection".to_string()),
///     default: Some("0".to_string()),
///     enum_values: None,
///     examples: Some(vec!["42".to_string(), "100".to_string()]),
///     location: None,
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Parameter {
    /// Human-readable description of what this parameter represents
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Default value for this parameter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,

    /// Enumeration of allowed values for this parameter
    #[serde(rename = "enum", skip_serializing_if = "Option::is_none")]
    pub enum_values: Option<Vec<String>>,

    /// Example values for this parameter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub examples: Option<Vec<String>>,

    /// Runtime expression specifying the location of the parameter value
    ///
    /// See <https://www.asyncapi.com/docs/reference/specification/v3.0.0#runtimeExpression>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Reference to a message definition
///
/// Messages can be defined either inline or as references to reusable components.
/// This enum supports both patterns, following the AsyncAPI 3.0 specification.
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{MessageRef, Message};
///
/// // Reference to a component message
/// let ref_msg = MessageRef::Reference {
///     reference: "#/components/messages/ChatMessage".to_string(),
/// };
///
/// // Inline message definition
/// let inline_msg = MessageRef::Inline(Box::new(Message {
///     name: Some("ChatMessage".to_string()),
///     title: Some("Chat Message".to_string()),
///     summary: Some("A chat message".to_string()),
///     description: None,
///     content_type: Some("application/json".to_string()),
///     payload: None,
///     ..Default::default()
/// }));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageRef {
    /// Reference to component message
    ///
    /// Points to a reusable message definition in the components section.
    /// Format: "#/components/messages/{messageName}"
    Reference {
        /// $ref path
        #[serde(rename = "$ref")]
        reference: String,
    },
    /// Inline message definition
    ///
    /// Embeds the message definition directly rather than referencing a component
    Inline(Box<Message>),
}

/// Message definition
///
/// Represents a message that can be sent or received through a channel.
/// Messages describe the structure, content type, and documentation for data
/// exchanged in asynchronous communication.
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{Message, Schema, SchemaObject};
/// use indexmap::IndexMap;
///
/// let message = Message {
///     name: Some("ChatMessage".to_string()),
///     title: Some("Chat Message".to_string()),
///     summary: Some("A message in a chat room".to_string()),
///     description: Some("Sent when a user posts a message".to_string()),
///     content_type: Some("application/json".to_string()),
///     payload: Some(Schema::Object(Box::new(SchemaObject {
///         schema_type: Some(serde_json::json!("object")),
///         properties: None,
///         required: None,
///         description: Some("Chat message payload".to_string()),
///         title: None,
///         enum_values: None,
///         const_value: None,
///         items: None,
///         additional_properties: None,
///         one_of: None,
///         any_of: None,
///         all_of: None,
///         additional: IndexMap::new(),
///     }))),
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Message {
    /// Message name
    ///
    /// A machine-readable identifier for the message (e.g., "ChatMessage", "user.join")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// Message title
    ///
    /// A human-readable title for the message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// Message summary
    ///
    /// A short summary of what the message is for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,

    /// Message description
    ///
    /// A detailed description of the message's purpose and usage
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Content type (e.g., "application/json")
    ///
    /// The MIME type of the message payload. Common values:
    /// - "application/json" (default for text messages)
    /// - "application/octet-stream" (binary data)
    /// - "application/x-protobuf" (Protocol Buffers)
    /// - "application/x-msgpack" (MessagePack)
    #[serde(rename = "contentType", skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,

    /// Application headers schema
    ///
    /// Must describe a map of key-value pairs. Per the specification this covers
    /// headers the application defines, not the protocol's own.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub headers: Option<Schema>,

    /// Where to find the ID used to trace or match this message
    #[serde(
        rename = "correlationId",
        skip_serializing_if = "Option::is_none",
        default
    )]
    pub correlation_id: Option<CorrelationIdRef>,

    /// Message payload schema
    ///
    /// JSON Schema defining the structure of the message payload
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Schema>,

    /// Protocol specific bindings.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub bindings: Option<MessageBindings>,

    /// Tags categorizing this message
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub tags: Option<Vec<TagRef>>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// A correlation ID reference, or an inline correlation ID
///
/// The `ToAsyncApiMessage` derive always emits [`CorrelationIdRef::Inline`];
/// [`CorrelationIdRef::Reference`] exists so documents that use `$ref` here parse.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CorrelationIdRef {
    /// Reference to a correlation ID defined elsewhere
    ///
    /// Format: "#/components/correlationIds/{name}"
    Reference {
        /// $ref path
        #[serde(rename = "$ref")]
        reference: String,
    },
    /// Inline correlation ID definition
    Inline(CorrelationId),
}

/// Location of the ID used for message tracing or matching
///
/// Corresponds to the AsyncAPI 3.0 [Correlation ID Object].
///
/// [Correlation ID Object]: https://www.asyncapi.com/docs/reference/specification/v3.0.0#correlationIdObject
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{CorrelationId, CorrelationIdRef, Message};
///
/// let message = Message {
///     name: Some("Question".to_string()),
///     correlation_id: Some(CorrelationIdRef::Inline(CorrelationId {
///         location: "$message.header#/correlationId".to_string(),
///         ..Default::default()
///     })),
///     ..Default::default()
/// };
///
/// let json = serde_json::to_value(&message).unwrap();
/// assert_eq!(json["correlationId"]["location"], "$message.header#/correlationId");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CorrelationId {
    /// Runtime expression, e.g. `$message.header#/correlationId`
    pub location: String,

    /// Human-readable description of the identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Protocol specific message bindings
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MessageBindings {
    /// Mqtt protocol specific message bindings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mqtt: Option<MqttMessageBindings>,
}

/// Mqtt response topic
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(untagged)]
pub enum MqttResponseTopic {
    /// Topic Uri
    Uri(String),
    /// Schema for the response topic
    Schema(Schema),
}

/// Mqtt message bindings
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MqttMessageBindings {
    /// Either: 0 (zero): Indicates that the payload is unspecified bytes, or 1: Indicates that the payload is UTF-8 encoded character data.
    #[serde(
        skip_serializing_if = "Option::is_none",
        rename = "payloadFormatIndicator"
    )]
    pub payload_format_indicator: Option<u8>,

    /// Correlation Data is used by the sender of the request message to identify which request the response message is for when it is received.
    #[serde(skip_serializing_if = "Option::is_none", rename = "correlationData")]
    pub correlation_data: Option<Schema>,

    /// String describing the content type of the message payload. This should not conflict with the contentType field of the associated AsyncAPI Message object.
    #[serde(skip_serializing_if = "Option::is_none", rename = "contentType")]
    pub content_type: Option<String>,

    /// The topic (channel URI) for a response message.
    #[serde(skip_serializing_if = "Option::is_none", rename = "responseTopic")]
    pub response_topic: Option<MqttResponseTopic>,

    /// The version of this binding. If omitted, "latest" MUST be assumed.
    #[serde(skip_serializing_if = "Option::is_none", rename = "bindingVersion")]
    pub binding_version: Option<String>,
}

/// Operation (send or receive)
///
/// Defines an action that can be performed on a channel. Operations describe
/// whether an application sends or receives messages through a specific channel.
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{Operation, OperationAction, ChannelRef};
///
/// let operation = Operation {
///     action: OperationAction::Send,
///     channel: ChannelRef {
///         reference: "#/channels/chat".to_string(),
///     },
///     messages: None,
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Operation {
    /// Operation action (send or receive)
    ///
    /// Specifies whether the application sends or receives messages
    pub action: OperationAction,

    /// Channel reference
    ///
    /// Points to the channel where this operation takes place
    pub channel: ChannelRef,

    /// Operation title
    ///
    /// A human-friendly title for the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// Operation summary
    ///
    /// A short summary of what the operation is about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,

    /// Messages for this operation
    ///
    /// Optional list of messages that can be used with this operation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<MessageRef>>,

    /// Protocol specific bindings
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub bindings: Option<OperationBindings>,

    /// Human-readable description of this operation
    ///
    /// Explains what the operation does. CommonMark syntax may be used for rich text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Reply information for a request/reply operation
    ///
    /// Describes where a reply to this operation is expected and which messages
    /// it may carry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<OperationReply>,

    /// Tags categorizing this operation
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub tags: Option<Vec<TagRef>>,

    /// Security schemes associated with this operation
    ///
    /// These are alternatives: satisfying any one of them authorizes the
    /// operation. Where server security also applies, it must be satisfied
    /// as well; operation security adds to it rather than replacing it.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub security: Option<Vec<SecuritySchemeRef>>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Reply definition for a request/reply operation
///
/// Corresponds to the AsyncAPI 3.0 [Operation Reply Object]. At least one of
/// `address` or `channel` is required by the specification for the reply to be
/// meaningful.
///
/// [Operation Reply Object]: https://www.asyncapi.com/docs/reference/specification/v3.0.0#operationReplyObject
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{ChannelRef, OperationReply, OperationReplyAddress};
///
/// let reply = OperationReply {
///     channel: Some(ChannelRef {
///         reference: "#/channels/chatReply".to_string(),
///     }),
///     address: Some(OperationReplyAddress {
///         location: "$message.header#/replyTo".to_string(),
///         description: Some("Runtime reply destination".to_string()),
///         ..Default::default()
///     }),
///     messages: None,
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OperationReply {
    /// Runtime location of the reply address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<OperationReplyAddress>,

    /// Channel the reply is sent to
    ///
    /// Points at a channel defined in this document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<ChannelRef>,

    /// Messages the reply may carry
    ///
    /// Per the specification these must reference messages of the reply channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<MessageRef>>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Runtime expression identifying where a reply should be sent
///
/// Corresponds to the AsyncAPI 3.0 [Operation Reply Address Object].
///
/// [Operation Reply Address Object]: https://www.asyncapi.com/docs/reference/specification/v3.0.0#operationReplyAddressObject
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OperationReplyAddress {
    /// Runtime expression, e.g. `$message.header#/replyTo`
    pub location: String,

    /// Human-readable description of the address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Protocol specific operation bindings
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct OperationBindings {
    /// Mqtt specific operation bindings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mqtt: Option<MqttOperationBindings>,
}

/// Mqtt operation bindings
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MqttOperationBindings {
    /// Defines the Quality of Service (QoS) levels for the message flow between client and server.
    /// Its value MUST be either 0 (At most once delivery), 1 (At least once delivery), or 2 (Exactly once delivery).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qos: Option<u8>,

    /// Whether the broker should retain the message or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retain: Option<bool>,

    /// Interval in seconds or a Schema Object containing the definition of the lifetime of the message.
    #[serde(
        skip_serializing_if = "Option::is_none",
        rename = "messageExpiryInterval"
    )]
    pub message_expiry_interval: Option<MqttBindingNumValue>,

    /// The version of this binding. If omitted, "latest" MUST be assumed.
    #[serde(skip_serializing_if = "Option::is_none", rename = "bindingVersion")]
    pub binding_version: Option<String>,
}

/// Operation action type
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OperationAction {
    /// Send message
    #[default]
    Send,
    /// Receive message
    Receive,
}

/// Reference to a channel
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChannelRef {
    /// $ref path
    #[serde(rename = "$ref")]
    pub reference: String,
}

/// Reusable components
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Components {
    /// Message definitions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<IndexMap<String, Message>>,

    /// Schema definitions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schemas: Option<IndexMap<String, Schema>>,

    /// Reusable tag definitions
    ///
    /// Tags declared here are referenced from `info`, servers, channels,
    /// operations, and messages as `#/components/tags/{name}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<IndexMap<String, Tag>>,

    /// Reusable security schemes, keyed by name
    ///
    /// Servers and operations reference these with
    /// `#/components/securitySchemes/{name}`.
    #[serde(
        rename = "securitySchemes",
        skip_serializing_if = "Option::is_none",
        default
    )]
    pub security_schemes: Option<IndexMap<String, SecuritySchemeRef>>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// A tag used to categorize parts of the document
///
/// Corresponds to the AsyncAPI 3.0 [Tag Object].
///
/// [Tag Object]: https://www.asyncapi.com/docs/reference/specification/v3.0.0#tagObject
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Tag {
    /// Tag name
    pub name: String,

    /// Human-readable description of the tag
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// A tag reference, or an inline tag definition
///
/// The `AsyncApi` derive always emits [`TagRef::Reference`] pointing into
/// `components.tags`; [`TagRef::Inline`] exists so hand-built specifications can
/// attach a one-off tag without declaring it.
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{Tag, TagRef};
///
/// let referenced = TagRef::Reference {
///     reference: "#/components/tags/chat".to_string(),
/// };
///
/// let inline = TagRef::Inline(Tag {
///     name: "chat".to_string(),
///     description: Some("Chat room messaging".to_string()),
///     ..Default::default()
/// });
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TagRef {
    /// Reference to a tag in the components section
    ///
    /// Format: "#/components/tags/{tagName}"
    Reference {
        /// $ref path
        #[serde(rename = "$ref")]
        reference: String,
    },
    /// Inline tag definition
    Inline(Tag),
}

/// A security scheme reference, or an inline security scheme
///
/// The `AsyncApi` derive always emits [`SecuritySchemeRef::Reference`] pointing
/// into `components.securitySchemes`; [`SecuritySchemeRef::Inline`] exists so
/// hand-built specifications can attach a one-off scheme without declaring it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SecuritySchemeRef {
    /// Reference to a security scheme in the components section
    ///
    /// Format: "#/components/securitySchemes/{schemeName}"
    Reference {
        /// $ref path
        #[serde(rename = "$ref")]
        reference: String,
    },
    /// Inline security scheme definition
    Inline(Box<SecurityScheme>),
}

/// A security scheme, as defined by the AsyncAPI 3.0 Security Scheme Object
///
/// Which optional fields are required depends on [`SecurityScheme::scheme_type`]:
///
/// | type | required fields |
/// |---|---|
/// | `httpApiKey` | `name`, `location` (`query`, `header` or `cookie`) |
/// | `apiKey` | `location` (`user` or `password`) |
/// | `http` | `scheme` (and optionally `bearer_format`) |
/// | `oauth2` | `flows` (and optionally `scopes`) |
/// | `openIdConnect` | `open_id_connect_url` (and optionally `scopes`) |
///
/// The other types need only `scheme_type`.
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{SecurityScheme, SecuritySchemeLocation, SecuritySchemeType};
///
/// let api_key = SecurityScheme {
///     scheme_type: SecuritySchemeType::HttpApiKey,
///     name: Some("X-API-Key".to_string()),
///     location: Some(SecuritySchemeLocation::Header),
///     ..Default::default()
/// };
///
/// let json = serde_json::to_value(&api_key).unwrap();
/// assert_eq!(json["type"], "httpApiKey");
/// assert_eq!(json["in"], "header");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecurityScheme {
    /// The type of the security scheme
    #[serde(rename = "type")]
    pub scheme_type: SecuritySchemeType,

    /// A short description of the security scheme
    ///
    /// CommonMark syntax can be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Name of the header, query or cookie parameter (`httpApiKey` only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// Where the API key is carried (`apiKey` and `httpApiKey`)
    #[serde(rename = "in", skip_serializing_if = "Option::is_none")]
    pub location: Option<SecuritySchemeLocation>,

    /// HTTP Authorization scheme, as in RFC 7235 (`http` only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,

    /// Hint for how a bearer token is formatted (`http` with scheme `bearer`)
    #[serde(rename = "bearerFormat", skip_serializing_if = "Option::is_none")]
    pub bearer_format: Option<String>,

    /// Supported OAuth2 flows (`oauth2` only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flows: Option<OAuthFlows>,

    /// OpenID Connect discovery URL (`openIdConnect` only)
    #[serde(rename = "openIdConnectUrl", skip_serializing_if = "Option::is_none")]
    pub open_id_connect_url: Option<String>,

    /// Scope names needed (`oauth2` and `openIdConnect`)
    ///
    /// An empty list means no scopes are needed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// The type of a [`SecurityScheme`]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum SecuritySchemeType {
    /// `userPassword`
    #[default]
    UserPassword,
    /// `apiKey`: an API key sent as the user or the password
    ApiKey,
    /// `X509`: a client certificate
    #[serde(rename = "X509")]
    X509,
    /// `symmetricEncryption`
    SymmetricEncryption,
    /// `asymmetricEncryption`
    AsymmetricEncryption,
    /// `httpApiKey`: an API key in a header, query parameter or cookie
    HttpApiKey,
    /// `http`: HTTP authentication, such as basic or bearer
    Http,
    /// `oauth2`
    Oauth2,
    /// `openIdConnect`
    OpenIdConnect,
    /// `plain`: SASL PLAIN
    Plain,
    /// `scramSha256`: SASL SCRAM-SHA-256
    ScramSha256,
    /// `scramSha512`: SASL SCRAM-SHA-512
    ScramSha512,
    /// `gssapi`: SASL GSSAPI
    Gssapi,
}

/// Where an API key is carried: the `in` field of a [`SecurityScheme`]
///
/// `User` and `Password` apply to `apiKey`; `Query`, `Header` and `Cookie`
/// apply to `httpApiKey`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SecuritySchemeLocation {
    /// The key is sent as the user
    User,
    /// The key is sent as the password
    Password,
    /// The key is a query parameter
    Query,
    /// The key is a header
    Header,
    /// The key is a cookie
    Cookie,
}

/// The OAuth2 flows a security scheme supports
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OAuthFlows {
    /// Implicit flow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implicit: Option<OAuthFlow>,

    /// Resource Owner Password Credentials flow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<OAuthFlow>,

    /// Client Credentials flow
    #[serde(rename = "clientCredentials", skip_serializing_if = "Option::is_none")]
    pub client_credentials: Option<OAuthFlow>,

    /// Authorization Code flow
    #[serde(rename = "authorizationCode", skip_serializing_if = "Option::is_none")]
    pub authorization_code: Option<OAuthFlow>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// Configuration for one OAuth2 flow
///
/// `authorization_url` is required for the implicit and authorization code
/// flows, and `token_url` for the password, client credentials and
/// authorization code flows.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OAuthFlow {
    /// Authorization URL (implicit and authorization code flows)
    #[serde(rename = "authorizationUrl", skip_serializing_if = "Option::is_none")]
    pub authorization_url: Option<String>,

    /// Token URL (password, client credentials and authorization code flows)
    #[serde(rename = "tokenUrl", skip_serializing_if = "Option::is_none")]
    pub token_url: Option<String>,

    /// URL for obtaining refresh tokens
    #[serde(rename = "refreshUrl", skip_serializing_if = "Option::is_none")]
    pub refresh_url: Option<String>,

    /// Scopes this flow offers: scope name to a short description
    #[serde(rename = "availableScopes", default)]
    pub available_scopes: IndexMap<String, String>,

    /// Specification extensions: `x-` fields, emitted inline on this object
    ///
    /// Only keys starting with `x-` are serialized or deserialized; any other
    /// key is skipped so it can never collide with a field the spec defines.
    #[serde(
        flatten,
        default,
        serialize_with = "crate::extensions::serialize",
        deserialize_with = "crate::extensions::deserialize",
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub extensions: IndexMap<String, serde_json::Value>,
}

/// JSON Schema object
///
/// Flexible representation that can hold any valid JSON Schema. This type supports
/// both schema references (using `$ref`) and complete inline schema definitions.
///
/// Schemas define the structure and validation rules for message payloads,
/// following the JSON Schema specification.
///
/// # Example
///
/// ## Reference Schema
///
/// ```rust
/// use asyncapi_rust_models::Schema;
///
/// let schema = Schema::Reference {
///     reference: "#/components/schemas/ChatMessage".to_string(),
/// };
/// ```
///
/// ## Object Schema
///
/// ```rust
/// use asyncapi_rust_models::{Schema, SchemaObject};
/// use indexmap::IndexMap;
///
/// let schema = Schema::Object(Box::new(SchemaObject {
///     schema_type: Some(serde_json::json!("object")),
///     properties: None,
///     required: Some(vec!["username".to_string(), "room".to_string()]),
///     description: Some("A chat message".to_string()),
///     title: Some("ChatMessage".to_string()),
///     enum_values: None,
///     const_value: None,
///     items: None,
///     additional_properties: None,
///     one_of: None,
///     any_of: None,
///     all_of: None,
///     additional: IndexMap::new(),
/// }));
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum Schema {
    /// Reference to another schema ($ref)
    ///
    /// Points to a reusable schema definition in the components section.
    /// Format: "#/components/schemas/{schemaName}"
    ///
    /// Only a lone `$ref` deserializes into this variant — see the hand-written
    /// [`Deserialize`] impl below for why.
    Reference {
        /// $ref path
        #[serde(rename = "$ref")]
        reference: String,
    },
    /// Full schema object (boxed to reduce enum size)
    ///
    /// Contains a complete JSON Schema definition with all properties inline
    Object(Box<SchemaObject>),
    /// Catch-all for valid JSON Schemas that don't match the above variants
    ///
    /// Handles minimal schemas like `{}`, `{"title": "..."}`, or boolean schemas
    /// (`true`/`false`) that are valid per the JSON Schema spec but carry no
    /// structural information. `schemars` emits these for open-ended types such
    /// as `serde_json::Value`.
    Any(serde_json::Value),
}

/// Hand-written so that `$ref` with siblings is not mistaken for a bare reference.
///
/// A derived `untagged` impl tries `Reference` first and, because serde ignores
/// unknown fields by default, matches *any* object containing a `$ref` — throwing
/// away every sibling keyword. JSON Schema 2020-12 permits those siblings, and
/// `schemars` depends on them: an internally-tagged newtype enum variant is
/// emitted as a `$ref` to the inner type plus the `properties`/`required` that
/// carry the tag discriminant. Under the derived impl the discriminant silently
/// disappeared from the generated payload, so the published schema rejected
/// messages that serde itself produces (#18).
///
/// Only an object whose sole key is `$ref` becomes [`Schema::Reference`];
/// anything else falls through to [`Schema::Object`], whose flattened
/// `additional` map preserves the `$ref` alongside the rest.
impl<'de> Deserialize<'de> for Schema {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;

        let Some(object) = value.as_object() else {
            // Boolean schemas (`true`/`false`) and other non-objects.
            return Ok(Schema::Any(value));
        };

        if object.len() == 1
            && let Some(reference) = object.get("$ref").and_then(|r| r.as_str())
        {
            return Ok(Schema::Reference {
                reference: reference.to_string(),
            });
        }

        match serde_json::from_value::<SchemaObject>(value.clone()) {
            Ok(schema_object) => Ok(Schema::Object(Box::new(schema_object))),
            Err(_) => Ok(Schema::Any(value)),
        }
    }
}

/// Schema object with all JSON Schema properties
///
/// Complete representation of a JSON Schema with support for all standard properties.
/// This struct provides fine-grained control over schema definitions for message payloads.
///
/// # Example
///
/// ```rust
/// use asyncapi_rust_models::{Schema, SchemaObject};
/// use indexmap::IndexMap;
///
/// // String property schema
/// let username_schema = Schema::Object(Box::new(SchemaObject {
///     schema_type: Some(serde_json::json!("string")),
///     properties: None,
///     required: None,
///     description: Some("User's display name".to_string()),
///     title: None,
///     enum_values: None,
///     const_value: None,
///     items: None,
///     additional_properties: None,
///     one_of: None,
///     any_of: None,
///     all_of: None,
///     additional: IndexMap::new(),
/// }));
///
/// // Object schema with properties
/// let mut properties = IndexMap::new();
/// properties.insert("username".to_string(), Box::new(username_schema));
///
/// let message_schema = SchemaObject {
///     schema_type: Some(serde_json::json!("object")),
///     properties: Some(properties),
///     required: Some(vec!["username".to_string()]),
///     description: Some("A chat message".to_string()),
///     title: Some("ChatMessage".to_string()),
///     enum_values: None,
///     const_value: None,
///     items: None,
///     additional_properties: None,
///     one_of: None,
///     any_of: None,
///     all_of: None,
///     additional: IndexMap::new(),
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaObject {
    /// Schema type
    ///
    /// The JSON Schema type: "object", "array", "string", "number", "integer", "boolean", "null"
    /// Can also be an array of types for schemas that allow multiple types (e.g., ["string", "null"])
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub schema_type: Option<serde_json::Value>,

    /// Properties (for object type)
    ///
    /// Map of property names to their schemas when schema_type is "object"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<IndexMap<String, Box<Schema>>>,

    /// Required properties
    ///
    /// List of property names that must be present (for object types)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<Vec<String>>,

    /// Description
    ///
    /// Human-readable description of what this schema represents
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Title
    ///
    /// A short title for the schema
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// Enum values
    ///
    /// List of allowed values (for enum types)
    #[serde(rename = "enum", skip_serializing_if = "Option::is_none")]
    pub enum_values: Option<Vec<serde_json::Value>>,

    /// Const value
    ///
    /// A single constant value that this schema must match
    #[serde(rename = "const", skip_serializing_if = "Option::is_none")]
    pub const_value: Option<serde_json::Value>,

    /// Items schema (for array type)
    ///
    /// Schema for array elements when schema_type is "array"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Box<Schema>>,

    /// Additional properties
    ///
    /// Schema for additional properties not explicitly defined (for object types)
    #[serde(
        rename = "additionalProperties",
        skip_serializing_if = "Option::is_none"
    )]
    pub additional_properties: Option<Box<Schema>>,

    /// OneOf schemas
    ///
    /// Value must match exactly one of these schemas (XOR logic)
    #[serde(rename = "oneOf", skip_serializing_if = "Option::is_none")]
    pub one_of: Option<Vec<Schema>>,

    /// AnyOf schemas
    ///
    /// Value must match at least one of these schemas (OR logic)
    #[serde(rename = "anyOf", skip_serializing_if = "Option::is_none")]
    pub any_of: Option<Vec<Schema>>,

    /// AllOf schemas
    ///
    /// Value must match all of these schemas (AND logic)
    #[serde(rename = "allOf", skip_serializing_if = "Option::is_none")]
    pub all_of: Option<Vec<Schema>>,

    /// Additional fields that may be present in the schema
    ///
    /// Captures any additional JSON Schema properties not explicitly defined above
    #[serde(flatten)]
    pub additional: IndexMap<String, serde_json::Value>,
}

impl Default for AsyncApiSpec {
    fn default() -> Self {
        Self {
            asyncapi: "3.0.0".to_string(),
            info: Info {
                title: "API".to_string(),
                version: "1.0.0".to_string(),
                description: None,
                tags: None,
                extensions: IndexMap::new(),
            },
            servers: None,
            channels: None,
            operations: None,
            components: None,
            extensions: IndexMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spec_serialization() {
        let spec = AsyncApiSpec::default();
        let json = serde_json::to_string(&spec).unwrap();
        assert!(json.contains("asyncapi"));
        assert!(json.contains("3.0.0"));
    }

    #[test]
    fn test_spec_deserialization() {
        let json = r#"{
            "asyncapi": "3.0.0",
            "info": {
                "title": "Test API",
                "version": "1.0.0"
            }
        }"#;
        let spec: AsyncApiSpec = serde_json::from_str(json).unwrap();
        assert_eq!(spec.asyncapi, "3.0.0");
        assert_eq!(spec.info.title, "Test API");
    }
}
