//! Procedural macro implementation for asyncapi-rust
//!
//! This crate provides the procedural macros that power `asyncapi-rust`, enabling
//! compile-time generation of AsyncAPI 3.0 specifications from Rust code.
//!
//! ## Overview
//!
//! Two derive macros are provided:
//!
//! ### `#[derive(ToAsyncApiMessage)]`
//!
//! Generates message metadata and JSON schemas from Rust types (structs or enums).
//!
//! - Works with [`serde`](https://serde.rs) for serialization patterns
//! - Uses [`schemars`](https://docs.rs/schemars) for JSON Schema generation
//! - Supports `#[asyncapi(...)]` helper attributes for documentation
//! - Generates methods: `asyncapi_message_names()`, `asyncapi_messages()`, etc.
//!
//! **Example:**
//! ```rust,ignore
//! use asyncapi_rust::{ToAsyncApiMessage, schemars::JsonSchema};
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Serialize, Deserialize, JsonSchema, ToAsyncApiMessage)]
//! #[serde(tag = "type")]
//! pub enum ChatMessage {
//!     #[serde(rename = "user.join")]
//!     #[asyncapi(
//!         summary = "User joins",
//!         description = "Sent when a user enters a room"
//!     )]
//!     UserJoin { username: String, room: String },
//!
//!     #[serde(rename = "chat.message")]
//!     #[asyncapi(summary = "Chat message")]
//!     Chat { username: String, room: String, text: String },
//! }
//!
//! // Generated methods available:
//! let names = ChatMessage::asyncapi_message_names();
//! let messages = ChatMessage::asyncapi_messages(); // Requires JsonSchema
//! ```
//!
//! ### `#[derive(AsyncApi)]`
//!
//! Generates complete AsyncAPI 3.0 specifications with servers, channels, and operations.
//!
//! - Requires `title` and `version` attributes
//! - Supports optional `description` attribute
//! - Use `#[asyncapi_server(...)]` to define servers
//! - Use `#[asyncapi_channel(...)]` to define channels
//! - Use `#[asyncapi_operation(...)]` to define operations
//! - Can use multiple of each attribute type
//!
//! **Example:**
//! ```rust,ignore
//! use asyncapi_rust::AsyncApi;
//!
//! #[derive(AsyncApi)]
//! #[asyncapi(
//!     title = "Chat API",
//!     version = "1.0.0",
//!     description = "Real-time chat application"
//! )]
//! #[asyncapi_server(
//!     name = "production",
//!     host = "chat.example.com",
//!     protocol = "wss",
//!     description = "Production WebSocket server"
//! )]
//! #[asyncapi_channel(
//!     name = "chat",
//!     address = "/ws/chat"
//! )]
//! #[asyncapi_operation(
//!     name = "sendMessage",
//!     action = "send",
//!     channel = "chat",
//!     messages = [ChatMessage]
//! )]
//! #[asyncapi_operation(
//!     name = "receiveMessage",
//!     action = "receive",
//!     channel = "chat",
//!     messages = [ChatMessage, SystemMessage]
//! )]
//! #[asyncapi_messages(ChatMessage, SystemMessage)]
//! struct ChatApi;
//!
//! // Generated method:
//! let spec = ChatApi::asyncapi_spec();
//! ```
//!
//! ## Supported Attributes
//!
//! ### `#[asyncapi(...)]` on message types
//!
//! Helper attributes for documenting messages (used with `ToAsyncApiMessage`):
//!
//! - `summary = "..."` - Short summary of the message
//! - `description = "..."` - Detailed description
//! - `title = "..."` - Human-readable title (defaults to message name)
//! - `content_type = "..."` - Content type (defaults to "application/json")
//! - `triggers_binary` - Flag for binary messages (sets content_type to "application/octet-stream")
//! - `headers = Type` - Type describing the application headers; must implement `JsonSchema`
//!   and serialize as a map
//! - `correlation_id(location = "...", description = "...")` - Where to find the ID that traces
//!   or matches this message, e.g. `location = "$message.header#/correlationId"`
//! - `tags = ["a", "b"]` - Tag names declared with `#[asyncapi_tag(...)]` on the API struct
//! - `extensions("x-..." = value, ...)` - Specification extensions (optional; see below)
//!
//! ### `#[asyncapi(...)]` on API specs
//!
//! Required attributes for complete specifications (used with `AsyncApi`):
//!
//! - `title = "..."` - API title (required)
//! - `version = "..."` - API version (required)
//! - `description = "..."` - API description (optional)
//! - `tags = ["a", "b"]` - Tag names to attach to `info`
//! - `extensions("x-..." = value, ...)` - Specification extensions on the document root
//! - `info_extensions("x-..." = value, ...)` - Specification extensions on `info`
//!
//! ### `#[asyncapi_tag(...)]`
//!
//! Declare a reusable tag; each becomes one entry in `components.tags`:
//!
//! - `name = "..."` - Tag name (required)
//! - `description = "..."` - Tag description (optional)
//! - `extensions("x-..." = value, ...)` - Specification extensions (optional; see below)
//!
//! Tags are referenced by name from `#[asyncapi(...)]`, `#[asyncapi_server(...)]`,
//! `#[asyncapi_channel(...)]`, `#[asyncapi_operation(...)]`, and message-level
//! `#[asyncapi(...)]` via `tags = [...]`. Referencing a name that was never declared
//! is a compile error.
//!
//! ### `#[asyncapi_security_scheme(...)]`
//!
//! Declare a reusable security scheme; each becomes one entry in
//! `components.securitySchemes`. Field names follow the AsyncAPI 3.0 Security
//! Scheme Object, except that its `name` is spelled `param_name` here because
//! `name` is the scheme's identifier:
//!
//! - `name = "..."` - Scheme identifier (required)
//! - `type = "..."` - One of `userPassword`, `apiKey`, `X509`, `symmetricEncryption`,
//!   `asymmetricEncryption`, `httpApiKey`, `http`, `oauth2`, `openIdConnect`, `plain`,
//!   `scramSha256`, `scramSha512`, `gssapi` (required)
//! - `description = "..."` - Scheme description (optional)
//! - `param_name = "..."` - Header, query or cookie parameter name (`httpApiKey`, required)
//! - `in = "..."` - `user` or `password` for `apiKey`; `query`, `header` or `cookie` for
//!   `httpApiKey` (required for both)
//! - `scheme = "..."` - HTTP Authorization scheme, e.g. `"bearer"` (`http`, required)
//! - `bearer_format = "..."` - Bearer token format hint (`http`, optional)
//! - `flows(...)` - OAuth2 flows (`oauth2`, required); see below
//! - `open_id_connect_url = "..."` - OpenID Connect discovery URL (`openIdConnect`, required)
//! - `scopes = ["a", "b"]` - Scopes needed (`oauth2` and `openIdConnect`, optional)
//! - `extensions("x-..." = value, ...)` - Specification extensions (optional)
//!
//! A field the scheme's `type` requires is a compile error when missing, and so is a
//! field that doesn't apply to that `type`.
//!
//! `flows(...)` takes one or more of `implicit(...)`, `password(...)`,
//! `client_credentials(...)` and `authorization_code(...)`, each with
//! `authorization_url` (implicit and authorization code), `token_url` (password,
//! client credentials and authorization code), an optional `refresh_url`,
//! `available_scopes("scope" = "description", ...)`, and `extensions(...)`. On an
//! `oauth2` scheme, every name in `scopes` must appear in some flow's
//! `available_scopes`.
//!
//! ```ignore
//! #[asyncapi_security_scheme(
//!     name = "oauth",
//!     type = "oauth2",
//!     flows(client_credentials(
//!         token_url = "https://auth.example.com/token",
//!         available_scopes("chat:read" = "Read messages", "chat:write" = "Post messages")
//!     )),
//!     scopes = ["chat:write"]
//! )]
//! #[asyncapi_security_scheme(name = "apiKey", type = "httpApiKey", param_name = "X-API-Key", in = "header")]
//! ```
//!
//! Schemes are referenced by name from `#[asyncapi_server(...)]` and
//! `#[asyncapi_operation(...)]` via `security = [...]`. The schemes in one list are
//! alternatives; operation security adds to server security rather than replacing it.
//! Referencing a name that was never declared is a compile error.
//!
//! ### `#[asyncapi_server(...)]`
//!
//! Define server connection information:
//!
//! - `name = "..."` - Server identifier (required)
//! - `host = "..."` - Server host/URL (required)
//! - `protocol = "..."` - Protocol (e.g., "wss", "ws", "grpc") (required)
//! - `description = "..."` - Server description (optional)
//! - `tags = ["a", "b"]` - Tag names for this server (optional)
//! - `security = ["a", "b"]` - Security scheme names; any one authorizes a connection (optional)
//! - `extensions("x-..." = value, ...)` - Specification extensions (optional; see below)
//!
//! ### `#[asyncapi_channel(...)]`
//!
//! Define communication channels:
//!
//! - `name = "..."` - Channel identifier (required)
//! - `address = "..."` - Channel path/address (optional)
//! - `title = "..."` - Channel title (optional)
//! - `summary = "..."` - Channel summary (optional)
//! - `description = "..."` - Channel description (optional)
//! - `tags = ["a", "b"]` - Tag names for this channel (optional)
//! - `extensions("x-..." = value, ...)` - Specification extensions (optional; see below)
//!
//! ### `#[asyncapi_operation(...)]`
//!
//! Define send/receive operations:
//!
//! - `name = "..."` - Operation identifier (required)
//! - `action = "send"|"receive"` - Operation type (required)
//! - `channel = "..."` - Channel reference (required)
//! - `title = "..."` - Operation title (optional)
//! - `summary = "..."` - Operation summary (optional)
//! - `description = "..."` - Operation description (optional)
//! - `messages = [Type1, Type2, ...]` - Message types available for this operation (optional)
//! - `reply(...)` - Reply information for request/reply operations (optional)
//! - `tags = ["a", "b"]` - Tag names for this operation (optional)
//! - `security = ["a", "b"]` - Security scheme names; any one authorizes the operation (optional)
//! - `extensions("x-..." = value, ...)` - Specification extensions (optional; see below)
//!
//! ### `reply(...)` inside `#[asyncapi_operation(...)]`
//!
//! Describes where a reply to the operation is expected:
//!
//! - `channel = "..."` - Channel the reply is sent to; must be a declared channel
//! - `address(location = "...", description = "...")` - Runtime expression for the
//!   reply destination, e.g. `location = "$message.header#/replyTo"`
//! - `messages = [Type1, ...]` - Message types the reply may carry (requires `channel`)
//!
//! At least one of `channel` or `address` is required. Reply messages are added to
//! the reply channel and to `components`, so the emitted
//! `#/channels/{channel}/messages/{message}` references resolve.
//!
//! ```ignore
//! #[asyncapi_operation(
//!     name = "askQuestion",
//!     action = "send",
//!     channel = "ask",
//!     messages = [Question],
//!     reply(
//!         channel = "answers",
//!         address(location = "$message.header#/replyTo"),
//!         messages = [Answer]
//!     )
//! )]
//! ```
//!
//! When the `messages` parameter is specified on operations, those messages are automatically
//! added to the channel that the operation references. Operation messages reference the channel's
//! messages (e.g., `#/channels/{channel}/messages/{message}`), while channel messages reference
//! the components section (e.g., `#/components/messages/{message}`), following AsyncAPI 3.0 spec.
//!
//! ### `extensions(...)`: specification extensions
//!
//! Every attribute above, and the nested `variable(...)`, `parameter(...)`,
//! `reply(...)`, `address(...)` and `correlation_id(...)`, accepts `extensions(...)` to add `x-` fields to
//! the object it generates. Keys must start with `x-`. Each value goes to
//! `serde_json::json!`, so it can be any JSON value written inline or a Rust
//! expression:
//!
//! ```ignore
//! const MAX_ROOMS: u32 = 50;
//!
//! #[asyncapi_channel(
//!     name = "chat",
//!     address = "/ws/chat",
//!     extensions(
//!         "x-owner" = "chat-team",
//!         "x-limits" = { "rooms": MAX_ROOMS, "burst": [1, 2] },
//!         "x-internal" = true
//!     )
//! )]
//! ```
//!
//! ## Integration with serde
//!
//! The macros respect serde attributes for naming and structure:
//!
//! - `#[serde(rename = "...")]` - Use custom name in AsyncAPI spec
//! - `#[serde(tag = "...")]` - Tagged enum with discriminator field
//! - `#[serde(skip)]` - Exclude fields from schema
//! - `#[serde(skip_serializing_if = "...")]` - Optional fields
//!
//! ## Integration with schemars
//!
//! JSON schemas are generated automatically using schemars:
//!
//! - Requires `JsonSchema` derive on message types
//! - Generates complete JSON Schema from Rust type definitions
//! - Supports nested types, generics, and references
//! - Schemas include validation rules from type constraints
//!
//! ## Generated Code
//!
//! The macros generate implementations with these methods:
//!
//! **From `ToAsyncApiMessage`:**
//! - `asyncapi_message_names() -> Vec<&'static str>` - Get all message names
//! - `asyncapi_message_count() -> usize` - Number of messages
//! - `asyncapi_tag_field() -> Option<&'static str>` - Serde tag field if present
//! - `asyncapi_messages() -> Vec<Message>` - Generate messages with schemas
//!
//! **From `AsyncApi`:**
//! - `asyncapi_spec() -> AsyncApiSpec` - Generate complete specification
//!
//! ## Implementation Notes
//!
//! - All code generation happens at compile time (proc macros)
//! - Zero runtime cost - generates plain Rust code
//! - Compile errors if documentation drifts from code
//! - Type-safe - uses Rust's type system for validation

#![warn(clippy::all)]

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, parse_macro_input};

mod asyncapi_attrs;
mod asyncapi_spec_attrs;
mod extensions;
mod security;
mod serde_attrs;

use asyncapi_attrs::extract_asyncapi_meta;
use asyncapi_spec_attrs::extract_asyncapi_spec_meta;
use extensions::extensions_tokens;
use serde_attrs::{
    apply_rename_all, extract_serde_rename, extract_serde_rename_all, extract_serde_tag,
};

/// Derive macro for generating AsyncAPI message metadata
///
/// # Example
///
/// ```rust,ignore
/// use asyncapi_rust::ToAsyncApiMessage;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Serialize, Deserialize, ToAsyncApiMessage)]
/// #[serde(tag = "type")]
/// pub enum Message {
///     #[serde(rename = "chat")]
///     Chat { room: String, text: String },
///     Echo { id: i64, text: String },
/// }
/// ```
#[proc_macro_derive(ToAsyncApiMessage, attributes(asyncapi))]
pub fn derive_to_asyncapi_message(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    // Extract serde tag attribute from enum
    let tag_field = extract_serde_tag(&input.attrs);
    let rename_all = extract_serde_rename_all(&input.attrs);

    // Struct to hold message metadata
    struct MessageMeta {
        /// Stable message identity used in components.messages and asyncapi_message_names().
        /// Defaults to the Rust variant/type identifier; overridable via
        /// `#[asyncapi(message_name = "...")]`.
        name: String,
        /// Wire discriminant value from serde rename (used for payload schema lookup).
        /// May be an empty string when `#[serde(rename = "")]`; defaults to variant ident.
        discriminant: String,
        summary: Option<String>,
        description: Option<String>,
        title: Option<String>,
        content_type: Option<String>,
        triggers_binary: bool,
        mqtt: Option<crate::asyncapi_attrs::MqttMessageBindingsMeta>,
        headers: Option<syn::Type>,
        correlation_id: Option<crate::asyncapi_attrs::CorrelationIdMeta>,
        tags: Vec<String>,
        extensions: Vec<crate::extensions::ExtensionMeta>,
    }

    // Parse enum variants or struct
    let messages = match &input.data {
        Data::Enum(data_enum) => {
            // Each variant is a message, so metadata on the enum itself is not
            // read. Say so instead of dropping these two silently.
            if let Ok(meta) = extract_asyncapi_meta(&input.attrs)
                && (meta.headers.is_some() || meta.correlation_id.is_some())
            {
                return syn::Error::new_spanned(
                    name,
                    "`headers` and `correlation_id` describe a single message; \
                     put them on the enum's variants",
                )
                .to_compile_error()
                .into();
            }

            let mut message_metas = Vec::new();

            for variant in &data_enum.variants {
                let variant_name = &variant.ident;
                let variant_ident_str = variant_name.to_string();

                // Wire discriminant: serde rename if present (even if empty), else the
                // container's rename_all rule applied to the variant ident, else the ident.
                let discriminant = extract_serde_rename(&variant.attrs)
                    .or_else(|| {
                        rename_all
                            .as_deref()
                            .and_then(|rule| apply_rename_all(rule, &variant_ident_str))
                    })
                    .unwrap_or_else(|| variant_ident_str.clone());

                // Extract asyncapi metadata
                let asyncapi_meta = match extract_asyncapi_meta(&variant.attrs) {
                    Ok(m) => m,
                    Err(e) => return e.to_compile_error().into(),
                };

                // Message identity: explicit message_name override, else variant ident.
                // We deliberately do NOT use the serde rename here — it may be empty,
                // non-unique across enums, or unsuitable as a code identifier.
                let message_name = asyncapi_meta
                    .message_name
                    .clone()
                    .unwrap_or_else(|| variant_ident_str.clone());

                message_metas.push(MessageMeta {
                    name: message_name,
                    discriminant,
                    summary: asyncapi_meta.summary,
                    description: asyncapi_meta.description,
                    title: asyncapi_meta.title,
                    content_type: asyncapi_meta.content_type,
                    triggers_binary: asyncapi_meta.triggers_binary,
                    mqtt: asyncapi_meta.mqtt,
                    headers: asyncapi_meta.headers,
                    correlation_id: asyncapi_meta.correlation_id,
                    tags: asyncapi_meta.tags,
                    extensions: asyncapi_meta.extensions,
                });
            }

            message_metas
        }
        Data::Struct(_) => {
            // For structs, extract metadata from the struct itself
            let asyncapi_meta = match extract_asyncapi_meta(&input.attrs) {
                Ok(m) => m,
                Err(e) => return e.to_compile_error().into(),
            };
            let struct_name = name.to_string();
            let message_name = asyncapi_meta
                .message_name
                .clone()
                .unwrap_or_else(|| struct_name.clone());

            vec![MessageMeta {
                name: message_name,
                discriminant: struct_name,
                summary: asyncapi_meta.summary,
                description: asyncapi_meta.description,
                title: asyncapi_meta.title,
                content_type: asyncapi_meta.content_type,
                triggers_binary: asyncapi_meta.triggers_binary,
                mqtt: asyncapi_meta.mqtt,
                headers: asyncapi_meta.headers,
                correlation_id: asyncapi_meta.correlation_id,
                tags: asyncapi_meta.tags,
                extensions: asyncapi_meta.extensions,
            }]
        }
        Data::Union(_) => {
            return syn::Error::new_spanned(name, "ToAsyncApiMessage cannot be derived for unions")
                .to_compile_error()
                .into();
        }
    };

    let message_count = messages.len();
    let message_literals = messages.iter().map(|m| m.name.as_str());

    // Prepare metadata for message generation
    let message_names_for_gen = messages.iter().map(|m| m.name.as_str());
    // Wire discriminant for each variant — used to look up per-variant schemas at runtime.
    let message_discriminants = messages.iter().map(|m| m.discriminant.as_str());
    let message_titles = messages.iter().map(|m| {
        if let Some(ref title) = m.title {
            quote! { Some(#title.to_string()) }
        } else {
            let name = &m.name;
            quote! { Some(#name.to_string()) }
        }
    });
    let message_summaries = messages.iter().map(|m| {
        if let Some(ref summary) = m.summary {
            quote! { Some(#summary.to_string()) }
        } else {
            quote! { None }
        }
    });
    let message_descriptions = messages.iter().map(|m| {
        if let Some(ref desc) = m.description {
            quote! { Some(#desc.to_string()) }
        } else {
            quote! { None }
        }
    });
    let message_content_types = messages.iter().map(|m| {
        if let Some(ref ct) = m.content_type {
            quote! { Some(#ct.to_string()) }
        } else if m.triggers_binary {
            quote! { Some("application/octet-stream".to_string()) }
        } else {
            quote! { Some("application/json".to_string()) }
        }
    });

    // Message tags reference `components.tags` by name. This derive can't see
    // the API struct's `#[asyncapi_tag(...)]` declarations, so the names are
    // emitted as-is; the `AsyncApi` derive is where declaration is enforced.
    let message_tags = messages.iter().map(|m| {
        if m.tags.is_empty() {
            quote! { None }
        } else {
            let names = &m.tags;
            quote! {
                Some(vec![#(
                    asyncapi_rust::TagRef::Reference {
                        reference: format!("#/components/tags/{}", #names),
                    }
                ),*])
            }
        }
    });

    let message_headers = messages.iter().map(|m| match &m.headers {
        Some(ty) => quote! { serde_json::from_value(headers_schema::<#ty>()).ok() },
        None => quote! { None },
    });

    let message_correlation_ids = messages.iter().map(|m| match &m.correlation_id {
        Some(correlation_id) => {
            let location = &correlation_id.location;
            let description = optional_string(&correlation_id.description);
            let extensions = extensions_tokens(&correlation_id.extensions);
            quote! {
                Some(asyncapi_rust::CorrelationIdRef::Inline(asyncapi_rust::CorrelationId {
                    location: #location.to_string(),
                    description: #description,
                    extensions: #extensions,
                }))
            }
        }
        None => quote! { None },
    });

    // Types outside the payload whose definitions `asyncapi_schemas()` must also
    // hoist. Variants often share one, so each is listed once.
    let mut hoisted_types: Vec<syn::Type> = Vec::new();
    for message in &messages {
        let mqtt = message.mqtt.as_ref();
        let response_topic = mqtt.and_then(|mqtt| match &mqtt.response_topic {
            Some(crate::asyncapi_attrs::ResponseTopicMeta::Reference(path)) => Some(path),
            _ => None,
        });
        let correlation_data = mqtt.and_then(|mqtt| mqtt.correlation_data.as_ref());
        let binding_types = [response_topic, correlation_data]
            .into_iter()
            .flatten()
            .map(|path| syn::parse_quote!(#path));

        for ty in message.headers.iter().cloned().chain(binding_types) {
            if !hoisted_types.contains(&ty) {
                hoisted_types.push(ty);
            }
        }
    }

    // Emitted only when used, so other types don't get a dead-code warning.
    let split_schema_fn = if hoisted_types.is_empty() {
        quote! {}
    } else {
        quote! {
            /// Schema for `T`, and separately the shared definitions it refers to.
            fn split_schema<T: schemars::JsonSchema>() -> (serde_json::Value, serde_json::Value) {
                let mut schema = serde_json::to_value(schemars::schema_for!(T))
                    .expect("Failed to serialize schema");
                rewrite_defs_refs(&mut schema);
                let defs = schema
                    .as_object_mut()
                    .and_then(|obj| obj.remove("$defs"))
                    .unwrap_or_default();
                (schema, defs)
            }
        }
    };
    let headers_schema_fn = if messages.iter().all(|m| m.headers.is_none()) {
        quote! {}
    } else {
        quote! {
            /// Schema for a headers type, which must describe a map.
            fn headers_schema<T: schemars::JsonSchema>() -> serde_json::Value {
                let (mut schema, _) = split_schema::<T>();

                // A schema with no `type` (a oneOf, say) can still describe a
                // map, so only a wrong type fails.
                if let Some(ty) = schema.get("type") {
                    if ty != "object" {
                        panic!(
                            "asyncapi-rust: message headers must be a map of key-value pairs, \
                             but the schema for `{}` has type {}",
                            std::any::type_name::<T>(),
                            ty
                        );
                    }
                }
                if let Some(obj) = schema.as_object_mut() {
                    obj.remove("$schema");
                }
                schema
            }
        }
    };

    let message_extensions = messages.iter().map(|m| extensions_tokens(&m.extensions));

    let message_mqtt_bindings = messages.iter().map(|m| {
        if let Some(ref mqtt) = m.mqtt {
            let payload_format_indicator = if let Some(s) = mqtt.payload_format_indicator {
                quote! { Some(#s) }
            } else {
                quote! { None }
            };
            let content_type = if let Some(s) = &mqtt.content_type {
                quote! { Some(#s.to_string()) }
            } else {
                quote! { None }
            };
            let binding_version = if let Some(s) = &mqtt.binding_version {
                quote! { Some(#s.to_string()) }
            } else {
                quote! { None }
            };
            let response_topic = match &mqtt.response_topic {
                Some(crate::asyncapi_attrs::ResponseTopicMeta::Uri(t)) => {
                    quote! {
                        Some(asyncapi_rust::MqttResponseTopic::Uri(
                            #t.to_string()
                        ))
                    }
                }
                Some(crate::asyncapi_attrs::ResponseTopicMeta::Reference(r)) => {
                    quote! {
                        Some(asyncapi_rust::MqttResponseTopic::Schema(
                            serde_json::from_value(split_schema::<#r>().0)
                                .expect("Failed to deserialize schema")
                        ))
                    }
                }
                _ => quote! { None },
            };

            let correlation_data = if let Some(c) = &mqtt.correlation_data {
                quote! {
                    Some(
                        serde_json::from_value::<asyncapi_rust::Schema>(split_schema::<#c>().0)
                            .expect("Failed to deserialize schema")
                    )
                }
            } else {
                quote! { None }
            };

            quote! {
                Some(
                    asyncapi_rust::MessageBindings {
                        mqtt: Some(asyncapi_rust::MqttMessageBindings {
                            payload_format_indicator: #payload_format_indicator,
                            content_type: #content_type,
                            binding_version: #binding_version,
                            response_topic: #response_topic,
                            correlation_data: #correlation_data
                        })
                    }
                )
            }
        } else {
            quote! { None }
        }
    });

    let tag_info = if let Some(tag) = tag_field {
        quote! {
            Some(#tag)
        }
    } else {
        quote! { None }
    };

    let expanded = quote! {
        // const _: () scopes the helper so it doesn't leak into the user's namespace
        const _: () = {
            /// Rewrites schemars' `#/$defs/X` refs to `#/components/schemas/X` in-place.
            fn rewrite_defs_refs(value: &mut serde_json::Value) {
                match value {
                    serde_json::Value::Object(map) => {
                        if let Some(r) = map.get_mut("$ref") {
                            if let Some(s) = r.as_str() {
                                if let Some(name) = s.strip_prefix("#/$defs/") {
                                    *r = serde_json::Value::String(
                                        format!("#/components/schemas/{}", name)
                                    );
                                }
                            }
                        }
                        for v in map.values_mut() {
                            rewrite_defs_refs(v);
                        }
                    }
                    serde_json::Value::Array(arr) => {
                        for v in arr.iter_mut() {
                            rewrite_defs_refs(v);
                        }
                    }
                    _ => {}
                }
            }

            #split_schema_fn
            #headers_schema_fn

            impl #name {
                /// Get AsyncAPI message names for this type
                pub fn asyncapi_message_names() -> Vec<&'static str> {
                    vec![#(#message_literals),*]
                }

                /// Get the number of messages in this type
                pub fn asyncapi_message_count() -> usize {
                    #message_count
                }

                /// Get the serde tag field name if this is a tagged enum
                pub fn asyncapi_tag_field() -> Option<&'static str> {
                    #tag_info
                }

                /// Return shared schema definitions for this type, keyed by name.
                ///
                /// These are the `$defs` that schemars generates for sub-types referenced
                /// by this type's variants, headers and bindings. The `AsyncApi` derive collects them into
                /// `components.schemas` so message payloads can reference them via
                /// `#/components/schemas/X` instead of embedding them inline.
                pub fn asyncapi_schemas() -> asyncapi_rust::indexmap::IndexMap<String, asyncapi_rust::Schema>
                where
                    Self: schemars::JsonSchema,
                {
                    use schemars::schema_for;
                    let schema = schema_for!(Self);
                    let schema_json = serde_json::to_value(&schema)
                        .expect("Failed to serialize schema");

                    let mut result = asyncapi_rust::indexmap::IndexMap::new();
                    if let Some(defs) = schema_json.get("$defs").and_then(|v| v.as_object()) {
                        for (name, def_schema) in defs {
                            let mut def = def_schema.clone();
                            rewrite_defs_refs(&mut def);
                            if let Ok(s) = serde_json::from_value::<asyncapi_rust::Schema>(def) {
                                result.insert(name.clone(), s);
                            }
                        }
                    }
                    #({
                        let (_, defs) = split_schema::<#hoisted_types>();
                        for (name, def) in defs.as_object().into_iter().flatten() {
                            if let Ok(s) = serde_json::from_value::<asyncapi_rust::Schema>(def.clone()) {
                                result.entry(name.clone()).or_insert(s);
                            }
                        }
                    })*
                    result
                }

                /// Generate AsyncAPI Message objects with JSON schemas.
                ///
                /// For internally-tagged enums each message carries only its own variant
                /// schema. `$ref`s within payloads point to `#/components/schemas/X`;
                /// the corresponding definitions are available via `asyncapi_schemas()`.
                pub fn asyncapi_messages() -> Vec<asyncapi_rust::Message>
                where
                    Self: schemars::JsonSchema,
                {
                    use schemars::schema_for;

                    let schema = schema_for!(Self);

                    // Convert schemars RootSchema to JSON
                    let schema_json = serde_json::to_value(&schema)
                        .expect("Failed to serialize schema");

                    // Build a discriminant→schema map using the actual serde tag field name.
                    let tag_field = Self::asyncapi_tag_field();
                    let mut variant_schemas: asyncapi_rust::indexmap::IndexMap<String, serde_json::Value> =
                        asyncapi_rust::indexmap::IndexMap::new();
                    if let Some(tag) = tag_field {
                        if let Some(variants) = schema_json.get("oneOf").and_then(|v| v.as_array()) {
                            for variant in variants {
                                let discriminant = variant
                                    .get("properties")
                                    .and_then(|props| props.get(tag))
                                    .and_then(|tag_prop| {
                                        tag_prop.get("const").or_else(|| {
                                            tag_prop
                                                .get("enum")
                                                .and_then(|e| e.as_array())
                                                .and_then(|a| a.first())
                                        })
                                    })
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_string());

                                if let Some(name) = discriminant {
                                    let mut variant_schema = variant.clone();
                                    // Drop $defs — they live in components.schemas, not the payload.
                                    if let Some(obj) = variant_schema.as_object_mut() {
                                        obj.remove("$defs");
                                    }
                                    rewrite_defs_refs(&mut variant_schema);
                                    variant_schemas.insert(name, variant_schema);
                                }
                            }
                        }
                    }

                    // Metadata arrays are baked in at compile time; schemas resolved at runtime.
                    let names: &[&str] = &[#(#message_names_for_gen),*];
                    // Discriminants are the serde rename values — used to look up per-variant
                    // schemas. Separate from names so empty renames and cross-enum collisions
                    // don't affect message identity.
                    let discriminants: &[&str] = &[#(#message_discriminants),*];
                    let titles: &[Option<String>] = &[#(#message_titles),*];
                    let summaries: &[Option<String>] = &[#(#message_summaries),*];
                    let descriptions: &[Option<String>] = &[#(#message_descriptions),*];
                    let content_types: &[Option<String>] = &[#(#message_content_types),*];
                    let bindings: &[Option<asyncapi_rust::MessageBindings>] = &[#(#message_mqtt_bindings),*];
                    let headers: &[Option<asyncapi_rust::Schema>] = &[#(#message_headers),*];
                    let correlation_ids: &[Option<asyncapi_rust::CorrelationIdRef>] =
                        &[#(#message_correlation_ids),*];
                    let tags: &[Option<Vec<asyncapi_rust::TagRef>>] = &[#(#message_tags),*];
                    let mut extensions: Vec<
                        asyncapi_rust::indexmap::IndexMap<String, asyncapi_rust::serde_json::Value>,
                    > = vec![#(#message_extensions),*];

                    let mut messages = Vec::with_capacity(names.len());
                    for i in 0..names.len() {
                        let msg_name = names[i];
                        let discriminant = discriminants[i];
                        let payload = if let Some(v) = variant_schemas.get(discriminant) {
                            serde_json::from_value(v.clone()).ok()
                        } else {
                            // Structs, untagged enums, or variants not in the map:
                            // remove $defs and rewrite refs in the full schema.
                            let mut fallback = schema_json.clone();
                            if let Some(obj) = fallback.as_object_mut() {
                                obj.remove("$defs");
                            }
                            rewrite_defs_refs(&mut fallback);
                            serde_json::from_value(fallback).ok()
                        };
                        messages.push(asyncapi_rust::Message {
                            name: Some(msg_name.to_string()),
                            title: titles[i].clone(),
                            summary: summaries[i].clone(),
                            description: descriptions[i].clone(),
                            content_type: content_types[i].clone(),
                            headers: headers[i].clone(),
                            correlation_id: correlation_ids[i].clone(),
                            payload,
                            bindings: bindings[i].clone(),
                            tags: tags[i].clone(),
                            extensions: std::mem::take(&mut extensions[i]),
                        });
                    }
                    messages
                }
            }
        };
    };

    TokenStream::from(expanded)
}

/// Derive macro for generating complete AsyncAPI specification
///
/// # Example
///
/// ```rust,ignore
/// use asyncapi_rust::AsyncApi;
///
/// #[derive(AsyncApi)]
/// #[asyncapi(
///     title = "Chat API",
///     version = "1.0.0",
///     description = "A real-time chat API"
/// )]
/// struct ChatApi;
/// ```
#[proc_macro_derive(
    AsyncApi,
    attributes(
        asyncapi,
        asyncapi_server,
        asyncapi_channel,
        asyncapi_operation,
        asyncapi_messages,
        asyncapi_tag,
        asyncapi_security_scheme
    )
)]
pub fn derive_asyncapi(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    // Extract asyncapi spec metadata
    let spec_meta = match extract_asyncapi_spec_meta(&input.attrs) {
        Ok(m) => m,
        Err(e) => return e.to_compile_error().into(),
    };

    // Validate required fields
    let title = match spec_meta.title {
        Some(t) => t,
        None => {
            return syn::Error::new_spanned(
                name,
                "AsyncApi requires a title attribute: #[asyncapi(title = \"...\")]",
            )
            .to_compile_error()
            .into();
        }
    };

    let version = match spec_meta.version {
        Some(v) => v,
        None => {
            return syn::Error::new_spanned(
                name,
                "AsyncApi requires a version attribute: #[asyncapi(version = \"...\")]",
            )
            .to_compile_error()
            .into();
        }
    };

    let description = if let Some(desc) = spec_meta.description {
        quote! { Some(#desc.to_string()) }
    } else {
        quote! { None }
    };

    // Tag references are validated against the `#[asyncapi_tag(...)]`
    // declarations, so a typo is a compile error, pointing at the name, rather
    // than a `$ref` into a components section that never gains the entry.
    let declared_tags: Vec<&str> = spec_meta
        .tag_defs
        .iter()
        .map(|tag| tag.name.as_str())
        .collect();

    let tag_refs =
        |names: &[syn::LitStr], site: &str| -> Result<proc_macro2::TokenStream, syn::Error> {
            if names.is_empty() {
                return Ok(quote! { None });
            }
            let entries = names
                .iter()
                .map(|lit| {
                    let name = lit.value();
                    if !declared_tags.contains(&name.as_str()) {
                        return Err(syn::Error::new(
                            lit.span(),
                            format!(
                                "unknown tag \"{name}\" on {site}; declare it with \
                             #[asyncapi_tag(name = \"{name}\", ...)]"
                            ),
                        ));
                    }
                    Ok(quote! {
                        asyncapi_rust::TagRef::Reference {
                            reference: format!("#/components/tags/{}", #name),
                        }
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;

            Ok(quote! { Some(vec![#(#entries),*]) })
        };

    // Security references work like tag references: each name must be
    // declared with #[asyncapi_security_scheme(...)].
    let declared_schemes: Vec<&str> = spec_meta
        .security_schemes
        .iter()
        .map(|scheme| scheme.name.as_str())
        .collect();

    let security_refs =
        |names: &[syn::LitStr], site: &str| -> Result<proc_macro2::TokenStream, syn::Error> {
            if names.is_empty() {
                return Ok(quote! { None });
            }
            let entries = names
                .iter()
                .map(|lit| {
                    let name = lit.value();
                    if !declared_schemes.contains(&name.as_str()) {
                        return Err(syn::Error::new(
                            lit.span(),
                            format!(
                                "unknown security scheme \"{name}\" on {site}; declare it with \
                                 #[asyncapi_security_scheme(name = \"{name}\", ...)]"
                            ),
                        ));
                    }
                    Ok(quote! {
                        asyncapi_rust::SecuritySchemeRef::Reference {
                            reference: format!("#/components/securitySchemes/{}", #name),
                        }
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;

            Ok(quote! { Some(vec![#(#entries),*]) })
        };

    let info_tags = match tag_refs(&spec_meta.tags, "the API") {
        Ok(tokens) => tokens,
        Err(err) => return err.to_compile_error().into(),
    };

    // Generate servers
    let servers_code = if spec_meta.servers.is_empty() {
        quote! { None }
    } else {
        let server_entries = spec_meta.servers.iter().map(|server| {
            let name = &server.name;
            let host = &server.host;
            let protocol = &server.protocol;
            let pathname = if let Some(p) = &server.pathname {
                quote! { Some(#p.to_string()) }
            } else {
                quote! { None }
            };
            let desc = if let Some(d) = &server.description {
                quote! { Some(#d.to_string()) }
            } else {
                quote! { None }
            };

            // Generate server variables
            let variables = if server.variables.is_empty() {
                quote! { None }
            } else {
                let var_entries = server.variables.iter().map(|var| {
                    let var_name = &var.name;
                    let var_desc = if let Some(d) = &var.description {
                        quote! { Some(#d.to_string()) }
                    } else {
                        quote! { None }
                    };
                    let var_default = if let Some(d) = &var.default {
                        quote! { Some(#d.to_string()) }
                    } else {
                        quote! { None }
                    };
                    let var_enum = if var.enum_values.is_empty() {
                        quote! { None }
                    } else {
                        let enum_vals = &var.enum_values;
                        quote! { Some(vec![#(#enum_vals.to_string()),*]) }
                    };
                    let var_examples = if var.examples.is_empty() {
                        quote! { None }
                    } else {
                        let examples = &var.examples;
                        quote! { Some(vec![#(#examples.to_string()),*]) }
                    };

                    let var_extensions = extensions_tokens(&var.extensions);

                    quote! {
                        server_variables.insert(
                            #var_name.to_string(),
                            asyncapi_rust::ServerVariable {
                                description: #var_desc,
                                default: #var_default,
                                enum_values: #var_enum,
                                examples: #var_examples,
                                extensions: #var_extensions,
                            }
                        );
                    }
                });

                quote! {
                    {
                        let mut server_variables = asyncapi_rust::indexmap::IndexMap::new();
                        #(#var_entries)*
                        Some(server_variables)
                    }
                }
            };

            let bindings = if let Some(mqtt) = &server.mqtt {
                let client_id = if let Some(s) = &mqtt.client_id {
                    quote! { Some(#s.to_string()) }
                } else {
                    quote! { None }
                };
                let clean_session = if let Some(s) = mqtt.clean_session {
                    quote! { Some(#s) }
                } else {
                    quote! { None }
                };
                let last_will = if let Some(lw) = &mqtt.last_will {
                    let topic = &lw.topic;
                    let qos = lw.qos;
                    let retain = lw.retain;
                    let message = &lw.message;
                    quote! {
                        Some(
                            asyncapi_rust::MqttLastWill {
                                topic: #topic.to_string(),
                                qos: #qos,
                                retain: #retain,
                                message: #message.to_string()
                            }
                        )
                    }
                } else {
                    quote! { None }
                };
                let binding_version = if let Some(s) = &mqtt.binding_version {
                    quote! { Some(#s.to_string()) }
                } else {
                    quote! { None }
                };

                let session_expiry_interval = match &mqtt.session_expiry_interval {
                    Some(crate::asyncapi_spec_attrs::MqttBindingNumValueMeta::Value(t)) => {
                        quote! {
                            Some(asyncapi_rust::MqttBindingNumValue::Value(
                                #t
                            ))
                        }
                    }
                    Some(crate::asyncapi_spec_attrs::MqttBindingNumValueMeta::Reference(r)) => {
                        quote! {
                            Some(asyncapi_rust::MqttBindingNumValue::Schema({
                                let schema = schemars::schema_for!(#r);

                                let schema_json = serde_json::to_value(&schema)
                                    .expect("Failed to serialize schema");

                                serde_json::from_value(schema_json)
                                    .expect("Failed to deserialize schema")
                            }))
                        }
                    }
                    _ => quote! { None },
                };

                let keep_alive = if let Some(k) = mqtt.keep_alive {
                    quote! { Some(#k) }
                } else {
                    quote! { None }
                };

                let max_packet_size = match &mqtt.maximum_packet_size {
                    Some(crate::asyncapi_spec_attrs::MqttBindingNumValueMeta::Value(t)) => {
                        quote! {
                            Some(asyncapi_rust::MqttBindingNumValue::Value(
                                #t
                            ))
                        }
                    }
                    Some(crate::asyncapi_spec_attrs::MqttBindingNumValueMeta::Reference(r)) => {
                        quote! {
                            Some(asyncapi_rust::MqttBindingNumValue::Schema({
                                let schema = schemars::schema_for!(#r);

                                let schema_json = serde_json::to_value(&schema)
                                    .expect("Failed to serialize schema");

                                serde_json::from_value(schema_json)
                                    .expect("Failed to deserialize schema")
                            }))
                        }
                    }
                    _ => quote! { None },
                };

                quote! {
                    Some(asyncapi_rust::ServerBindings {
                        mqtt: Some(asyncapi_rust::MqttServerBindings {
                            client_id: #client_id,
                            clean_session: #clean_session,
                            session_expiry_interval: #session_expiry_interval,
                            binding_version: #binding_version,
                            last_will: #last_will,
                            keep_alive: #keep_alive,
                            max_packet_size: #max_packet_size
                        })
                    })
                }
            } else {
                quote! { None }
            };

            let server_tags = match tag_refs(&server.tags, &format!("server '{}'", name)) {
                Ok(tokens) => tokens,
                Err(err) => return err.to_compile_error(),
            };

            let server_extensions = extensions_tokens(&server.extensions);
            let server_security =
                match security_refs(&server.security, &format!("server '{}'", name)) {
                    Ok(tokens) => tokens,
                    Err(err) => return err.to_compile_error(),
                };

            quote! {
                servers.insert(
                    #name.to_string(),
                    asyncapi_rust::Server {
                        host: #host.to_string(),
                        protocol: #protocol.to_string(),
                        pathname: #pathname,
                        description: #desc,
                        variables: #variables,
                        bindings: #bindings,
                        tags: #server_tags,
                        security: #server_security,
                        extensions: #server_extensions,
                    }
                );
            }
        });

        quote! {
            {
                let mut servers = asyncapi_rust::indexmap::IndexMap::new();
                #(#server_entries)*
                Some(servers)
            }
        }
    };

    // Generate channels
    let channels_code = if spec_meta.channels.is_empty() {
        quote! { None }
    } else {
        let channel_entries = spec_meta.channels.iter().map(|channel| {
            let name = &channel.name;
            let address = if let Some(addr) = &channel.address {
                quote! { Some(#addr.to_string()) }
            } else {
                quote! { None }
            };
            let title = optional_string(&channel.title);
            let summary = optional_string(&channel.summary);
            let description = optional_string(&channel.description);
            let channel_extensions = extensions_tokens(&channel.extensions);

            // Generate channel parameters
            let parameters = if channel.parameters.is_empty() {
                quote! { None }
            } else {
                let param_entries = channel.parameters.iter().map(|param| {
                    let param_name = &param.name;
                    let param_desc = if let Some(d) = &param.description {
                        quote! { Some(#d.to_string()) }
                    } else {
                        quote! { None }
                    };
                    let param_default = if let Some(d) = &param.default {
                        quote! { Some(#d.to_string()) }
                    } else {
                        quote! { None }
                    };
                    let param_enum = if param.enum_values.is_empty() {
                        quote! { None }
                    } else {
                        let vals = &param.enum_values;
                        quote! { Some(vec![#(#vals.to_string()),*]) }
                    };
                    let param_examples = if param.examples.is_empty() {
                        quote! { None }
                    } else {
                        let vals = &param.examples;
                        quote! { Some(vec![#(#vals.to_string()),*]) }
                    };
                    let param_location = if let Some(l) = &param.location {
                        quote! { Some(#l.to_string()) }
                    } else {
                        quote! { None }
                    };

                    let param_extensions = extensions_tokens(&param.extensions);

                    quote! {
                        channel_parameters.insert(
                            #param_name.to_string(),
                            asyncapi_rust::Parameter {
                                description: #param_desc,
                                default: #param_default,
                                enum_values: #param_enum,
                                examples: #param_examples,
                                location: #param_location,
                                extensions: #param_extensions,
                            }
                        );
                    }
                });

                quote! {
                    {
                        let mut channel_parameters = asyncapi_rust::indexmap::IndexMap::new();
                        #(#param_entries)*
                        Some(channel_parameters)
                    }
                }
            };

            // Collect messages from all operations that reference this channel,
            // either as their own channel or as the channel a reply is sent to.
            // Reply messages must live on the reply channel for the
            // `#/channels/{c}/messages/{m}` refs the reply emits to resolve.
            let channel_name_str = name.as_str();
            let message_types_for_channel: Vec<&syn::Path> = spec_meta
                .operations
                .iter()
                .flat_map(|op| {
                    let own = (op.channel == channel_name_str)
                        .then(|| op.messages.iter())
                        .into_iter()
                        .flatten();
                    let replied = op
                        .reply
                        .as_ref()
                        .filter(|reply| reply.channel.as_deref() == Some(channel_name_str))
                        .map(|reply| reply.messages.iter())
                        .into_iter()
                        .flatten();
                    own.chain(replied)
                })
                .collect();

            let messages_field = if message_types_for_channel.is_empty() {
                quote! { None }
            } else {
                let message_calls: Vec<_> = message_types_for_channel
                    .iter()
                    .map(|type_name| {
                        quote! {
                            // Call asyncapi_message_names() for this type and add references
                            for msg_name in #type_name::asyncapi_message_names() {
                                channel_messages.insert(
                                    msg_name.to_string(),
                                    asyncapi_rust::MessageRef::Reference {
                                        reference: format!("#/components/messages/{}", msg_name),
                                    }
                                );
                            }
                        }
                    })
                    .collect();

                quote! {
                    {
                        let mut channel_messages = asyncapi_rust::indexmap::IndexMap::new();
                        #(#message_calls)*
                        Some(channel_messages)
                    }
                }
            };

            let channel_tags = match tag_refs(&channel.tags, &format!("channel '{}'", name)) {
                Ok(tokens) => tokens,
                Err(err) => return err.to_compile_error(),
            };

            quote! {
                channels.insert(
                    #name.to_string(),
                    asyncapi_rust::Channel {
                        address: #address,
                        title: #title,
                        summary: #summary,
                        description: #description,
                        messages: #messages_field,
                        parameters: #parameters,
                        tags: #channel_tags,
                        extensions: #channel_extensions,
                    }
                );
            }
        });

        quote! {
            {
                let mut channels = asyncapi_rust::indexmap::IndexMap::new();
                #(#channel_entries)*
                Some(channels)
            }
        }
    };

    // Generate operations
    let operations_code = if spec_meta.operations.is_empty() {
        quote! { None }
    } else {
        let operation_entries = spec_meta.operations.iter().map(|operation| {
            let name = &operation.name;
            let channel_ref = &operation.channel;
            let action = &operation.action;

            // Validate that the operation references a declared channel
            if !spec_meta
                .channels
                .iter()
                .any(|channel| channel.name == *channel_ref)
            {
                return syn::Error::new_spanned(
                    channel_ref,
                    format!(
                        "Operation '{}' references unknown channel '{}'",
                        name, channel_ref
                    ),
                )
                .to_compile_error();
            }

            let title = optional_string(&operation.title);
            let summary = optional_string(&operation.summary);
            let description = optional_string(&operation.description);
            let operation_extensions = extensions_tokens(&operation.extensions);
            let operation_security =
                match security_refs(&operation.security, &format!("operation '{}'", name)) {
                    Ok(tokens) => tokens,
                    Err(err) => return err.to_compile_error(),
                };

            let operation_tags = match tag_refs(&operation.tags, &format!("operation '{}'", name)) {
                Ok(tokens) => tokens,
                Err(err) => return err.to_compile_error(),
            };

            // Validate that a reply channel, when given, is also declared
            if let Some(reply_channel) = operation.reply.as_ref().and_then(|r| r.channel.as_ref())
                && !spec_meta
                    .channels
                    .iter()
                    .any(|channel| channel.name == *reply_channel)
            {
                return syn::Error::new_spanned(
                    reply_channel,
                    format!(
                        "Operation '{}' replies to unknown channel '{}'",
                        name, reply_channel
                    ),
                )
                .to_compile_error();
            }

            // Reply messages are referenced from the reply channel, so a reply
            // that lists messages needs a channel to hang them on.
            if let Some(reply) = &operation.reply
                && !reply.messages.is_empty()
                && reply.channel.is_none()
            {
                return syn::Error::new_spanned(
                    name,
                    format!(
                        "Operation '{}' declares reply messages but no reply `channel = \"...\"`; \
                         reply messages are referenced from the reply channel",
                        name
                    ),
                )
                .to_compile_error();
            }

            let reply_field = if let Some(reply) = &operation.reply {
                let reply_extensions = extensions_tokens(&reply.extensions);
                let reply_address = if let Some(address) = &reply.address {
                    let location = &address.location;
                    let address_extensions = extensions_tokens(&address.extensions);
                    let addr_desc = if let Some(d) = &address.description {
                        quote! { Some(#d.to_string()) }
                    } else {
                        quote! { None }
                    };
                    quote! {
                        Some(asyncapi_rust::OperationReplyAddress {
                            location: #location.to_string(),
                            description: #addr_desc,
                            extensions: #address_extensions,
                        })
                    }
                } else {
                    quote! { None }
                };

                let reply_channel_field = if let Some(c) = &reply.channel {
                    quote! {
                        Some(asyncapi_rust::ChannelRef {
                            reference: format!("#/channels/{}", #c),
                        })
                    }
                } else {
                    quote! { None }
                };

                let reply_messages_field = if reply.messages.is_empty() {
                    quote! { None }
                } else {
                    // Safe to unwrap: the check above rejects reply messages
                    // without a reply channel.
                    let reply_channel = reply.channel.as_ref().unwrap();
                    let message_calls = reply.messages.iter().map(|type_name| {
                        quote! {
                            for msg_name in #type_name::asyncapi_message_names() {
                                reply_message_refs
                                    .entry(msg_name.to_string())
                                    .or_insert_with(|| {
                                        asyncapi_rust::MessageRef::Reference {
                                            reference: format!(
                                                "#/channels/{}/messages/{}",
                                                #reply_channel,
                                                msg_name
                                            ),
                                        }
                                    });
                            }
                        }
                    });

                    quote! {
                        {
                            let mut reply_message_refs =
                                asyncapi_rust::indexmap::IndexMap::new();

                            #(#message_calls)*

                            Some(reply_message_refs.into_values().collect())
                        }
                    }
                };

                quote! {
                    Some(asyncapi_rust::OperationReply {
                        address: #reply_address,
                        channel: #reply_channel_field,
                        messages: #reply_messages_field,
                        extensions: #reply_extensions,
                    })
                }
            } else {
                quote! { None }
            };

            // Convert action string to OperationAction enum
            let action_enum = if action == "send" {
                quote! { asyncapi_rust::OperationAction::Send }
            } else if action == "receive" {
                quote! { asyncapi_rust::OperationAction::Receive }
            } else {
                return syn::Error::new_spanned(
                    name,
                    format!("Invalid action '{}', must be 'send' or 'receive'", action),
                )
                .to_compile_error();
            };

            // Generate messages references if any messages are specified
            let messages_field = if operation.messages.is_empty() {
                quote! { None }
            } else {
                let message_calls: Vec<_> = operation
                    .messages
                    .iter()
                    .map(|type_name| {
                        quote! {
                            for msg_name in #type_name::asyncapi_message_names() {
                                message_refs
                                    .entry(msg_name.to_string())
                                    .or_insert_with(|| {
                                        asyncapi_rust::MessageRef::Reference {
                                            reference: format!(
                                                "#/channels/{}/messages/{}",
                                                #channel_ref,
                                                msg_name
                                            ),
                                        }
                                    });
                            }
                        }
                    })
                    .collect();

                quote! {
                    {
                        let mut message_refs =
                            asyncapi_rust::indexmap::IndexMap::new();

                        #(#message_calls)*

                        Some(message_refs.into_values().collect())
                    }
                }
            };

            let bindings = if let Some(mqtt) = &operation.mqtt {
                let qos = if let Some(s) = mqtt.qos {
                    quote! { Some(#s) }
                } else {
                    quote! { None }
                };

                let retain = if let Some(b) = mqtt.retain {
                    quote! { Some(#b) }
                } else {
                    quote! { None }
                };

                let binding_version = if let Some(s) = &mqtt.binding_version {
                    quote! { Some(#s.to_string()) }
                } else {
                    quote! { None }
                };

                let message_expiry = match &mqtt.message_expiry_interval {
                    Some(crate::asyncapi_spec_attrs::MqttBindingNumValueMeta::Value(t)) => {
                        quote! {
                            Some(asyncapi_rust::MqttBindingNumValue::Value(
                                #t
                            ))
                        }
                    }
                    Some(crate::asyncapi_spec_attrs::MqttBindingNumValueMeta::Reference(r)) => {
                        quote! {
                            Some(asyncapi_rust::MqttBindingNumValue::Schema({
                                let schema = schemars::schema_for!(#r);

                                let schema_json = serde_json::to_value(&schema)
                                    .expect("Failed to serialize schema");

                                serde_json::from_value(schema_json)
                                    .expect("Failed to deserialize schema")
                            }))
                        }
                    }
                    _ => quote! { None },
                };

                quote! {
                    Some(asyncapi_rust::OperationBindings {
                        mqtt: Some(asyncapi_rust::MqttOperationBindings {
                            qos: #qos,
                            retain: #retain,
                            message_expiry_interval: #message_expiry,
                            binding_version: #binding_version,
                        })
                    })
                }
            } else {
                quote! { None }
            };

            quote! {
                operations.insert(
                    #name.to_string(),
                    asyncapi_rust::Operation {
                        action: #action_enum,
                        channel: asyncapi_rust::ChannelRef {
                            reference: format!("#/channels/{}", #channel_ref),
                        },
                        title: #title,
                        summary: #summary,
                        description: #description,
                        messages: #messages_field,
                        bindings: #bindings,
                        reply: #reply_field,
                        tags: #operation_tags,
                        security: #operation_security,
                        extensions: #operation_extensions,
                    }
                );
            }
        });

        quote! {
            {
                let mut operations = asyncapi_rust::indexmap::IndexMap::new();
                #(#operation_entries)*
                Some(operations)
            }
        }
    };

    // Generate components with messages and hoisted shared schemas
    let mut all_message_types = spec_meta.message_types.clone();

    for type_name in spec_meta.operations.iter().flat_map(|operation| {
        operation.messages.iter().chain(
            operation
                .reply
                .iter()
                .flat_map(|reply| reply.messages.iter()),
        )
    }) {
        if !all_message_types.contains(type_name) {
            all_message_types.push(type_name.clone());
        }
    }

    // Declared tags become components.tags entries, in declaration order.
    let tag_entries: Vec<_> = spec_meta
        .tag_defs
        .iter()
        .map(|tag| {
            let tag_name = &tag.name;
            let tag_description = if let Some(d) = &tag.description {
                quote! { Some(#d.to_string()) }
            } else {
                quote! { None }
            };
            let tag_extensions = extensions_tokens(&tag.extensions);
            quote! {
                tags.insert(
                    #tag_name.to_string(),
                    asyncapi_rust::Tag {
                        name: #tag_name.to_string(),
                        description: #tag_description,
                        extensions: #tag_extensions,
                    },
                );
            }
        })
        .collect();

    let tags_code = if tag_entries.is_empty() {
        quote! { None }
    } else {
        quote! {
            {
                let mut tags = asyncapi_rust::indexmap::IndexMap::new();
                #(#tag_entries)*
                Some(tags)
            }
        }
    };

    let security_schemes_code = if spec_meta.security_schemes.is_empty() {
        quote! { None }
    } else {
        let entries = spec_meta.security_schemes.iter().map(|scheme| {
            let name = &scheme.name;
            let tokens = security::security_scheme_tokens(scheme);
            quote! {
                security_schemes.insert(
                    #name.to_string(),
                    asyncapi_rust::SecuritySchemeRef::Inline(Box::new(#tokens)),
                );
            }
        });
        quote! {
            {
                let mut security_schemes = asyncapi_rust::indexmap::IndexMap::new();
                #(#entries)*
                Some(security_schemes)
            }
        }
    };

    let components_code = if all_message_types.is_empty()
        && tag_entries.is_empty()
        && spec_meta.security_schemes.is_empty()
    {
        quote! { None }
    } else if all_message_types.is_empty() {
        // Tags or security schemes only: no message types to walk.
        quote! {
            Some(asyncapi_rust::Components {
                messages: None,
                schemas: None,
                tags: #tags_code,
                security_schemes: #security_schemes_code,
                extensions: asyncapi_rust::indexmap::IndexMap::new(),
            })
        }
    } else {
        let type_calls = all_message_types.iter().map(|type_name| {
            quote! {
                for msg in #type_name::asyncapi_messages() {
                    if let Some(ref name) = msg.name {
                        if messages.contains_key(name.as_str()) {
                            panic!(
                                "asyncapi-rust: message name collision for '{}' from {}. \
                                 Use #[asyncapi(message_name = \"...\")] on one variant to disambiguate.",
                                name,
                                stringify!(#type_name)
                            );
                        }
                        messages.insert(name.clone(), msg.clone());
                    }
                }
                // Hoist shared $defs into components.schemas (first writer wins on name collision)
                for (name, schema) in #type_name::asyncapi_schemas() {
                    schemas.entry(name).or_insert(schema);
                }
            }
        });

        quote! {
            {
                let mut messages = asyncapi_rust::indexmap::IndexMap::new();
                let mut schemas = asyncapi_rust::indexmap::IndexMap::new();
                #(#type_calls)*
                Some(asyncapi_rust::Components {
                    messages: if messages.is_empty() { None } else { Some(messages) },
                    schemas: if schemas.is_empty() { None } else { Some(schemas) },
                    tags: #tags_code,
                    security_schemes: #security_schemes_code,
                    extensions: asyncapi_rust::indexmap::IndexMap::new(),
                })
            }
        }
    };

    let root_extensions = extensions_tokens(&spec_meta.extensions);
    let info_extensions = extensions_tokens(&spec_meta.info_extensions);

    let expanded = quote! {
        impl #name {
            /// Generate the AsyncAPI specification
            ///
            /// Returns an AsyncApiSpec with Info, Servers, Channels, and Operations
            /// sections populated from attributes.
            pub fn asyncapi_spec() -> asyncapi_rust::AsyncApiSpec {
                asyncapi_rust::AsyncApiSpec {
                    asyncapi: "3.0.0".to_string(),
                    info: asyncapi_rust::Info {
                        title: #title.to_string(),
                        version: #version.to_string(),
                        description: #description,
                        tags: #info_tags,
                        extensions: #info_extensions,
                    },
                    servers: #servers_code,
                    channels: #channels_code,
                    operations: #operations_code,
                    components: #components_code,
                    extensions: #root_extensions,
                }
            }
        }
    };

    TokenStream::from(expanded)
}

/// `Some("...".to_string())` for a set attribute, `None` otherwise.
fn optional_string(value: &Option<String>) -> proc_macro2::TokenStream {
    match value {
        Some(s) => quote! { Some(#s.to_string()) },
        None => quote! { None },
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_placeholder() {
        // Macro expansion tests will go here
    }
}
