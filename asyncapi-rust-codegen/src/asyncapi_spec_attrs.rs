//! Utilities for parsing asyncapi spec-level attributes

use crate::extensions::{ExtensionMeta, parse_extensions_into};
use crate::security::{SecuritySchemeMeta, extract_security_scheme};
use syn::spanned::Spanned;
use syn::{Attribute, LitStr, Path};

/// Convert a parsed type into the plain type path the message lists require.
///
/// Message lists are turned into `#path::asyncapi_message_names()` calls, which
/// only works for a generic-free path. Parsing the list as `Type` rather than
/// `Path` lets us reject everything else with a diagnostic that names the
/// offending type, instead of letting a generic argument fail deep inside
/// `syn`'s path parser as "comparison operators cannot be chained" followed by
/// "proc-macro derive produced unparsable tokens" (#23).
fn message_type_path(ty: syn::Type, attr_name: &str) -> syn::Result<Path> {
    let syn::Type::Path(type_path) = &ty else {
        return Err(syn::Error::new_spanned(
            &ty,
            format!(
                "`{attr_name}` expects a type path, e.g. `MyMessage` or `crate::msgs::MyMessage`"
            ),
        ));
    };

    if type_path.qself.is_some() {
        return Err(syn::Error::new_spanned(
            &ty,
            format!("`{attr_name}` does not support qualified paths; use a plain type path"),
        ));
    }

    if let Some(segment) = type_path
        .path
        .segments
        .iter()
        .find(|segment| !segment.arguments.is_none())
    {
        return Err(syn::Error::new_spanned(
            &ty,
            format!(
                "`{attr_name}` does not support generic types, but `{}` has generic arguments. \
                 Use a concrete type alias instead, e.g. `type MyMessage = Wrapper<Inner>;`",
                segment.ident
            ),
        ));
    }

    Ok(type_path.path.clone())
}

/// Parse a list of names, `tags = ["a", "b"]` or `security = ["a", "b"]`,
/// from nested meta.
///
/// The names are references, resolved against the `#[asyncapi_tag(...)]` or
/// `#[asyncapi_security_scheme(...)]` declarations when the spec is generated,
/// so an unknown name becomes a compile error rather than a dangling `$ref`.
/// The literals are kept so that error can point at the misspelled name.
fn extract_name_refs(nested: &syn::meta::ParseNestedMeta) -> syn::Result<Vec<LitStr>> {
    use syn::Token;
    use syn::punctuated::Punctuated;

    let _ = nested.value()?;
    let content;
    syn::bracketed!(content in nested.input);
    let names: Punctuated<LitStr, Token![,]> =
        content.parse_terminated(|stream| stream.parse(), Token![,])?;
    Ok(names.into_iter().collect())
}

/// Extract a tag declaration from `#[asyncapi_tag(name = "...", description = "...")]`
fn extract_tag_def(attr: &Attribute) -> syn::Result<TagMeta> {
    let mut name = None;
    let mut description = None;
    let mut extensions = Vec::new();

    attr.parse_nested_meta(|nested| {
        if nested.path.is_ident("name") {
            let value = nested.value()?;
            let s: LitStr = value.parse()?;
            name = Some(s.value());
        } else if nested.path.is_ident("description") {
            let value = nested.value()?;
            let s: LitStr = value.parse()?;
            description = Some(s.value());
        } else if nested.path.is_ident("extensions") {
            parse_extensions_into(&nested, &mut extensions)?;
        }
        Ok(())
    })?;

    let Some(name) = name else {
        return Err(syn::Error::new_spanned(
            attr,
            "`#[asyncapi_tag(...)]` requires `name = \"...\"`",
        ));
    };

    Ok(TagMeta {
        name,
        description,
        extensions,
    })
}

/// AsyncAPI spec metadata extracted from attributes
#[derive(Debug, Default, Clone)]
pub struct AsyncApiSpecMeta {
    pub title: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub servers: Vec<ServerMeta>,
    pub channels: Vec<ChannelMeta>,
    pub operations: Vec<OperationMeta>,
    pub message_types: Vec<Path>,
    /// Tags declared with #[asyncapi_tag(...)], becoming components.tags
    pub tag_defs: Vec<TagMeta>,
    /// Tag names referenced from #[asyncapi(tags = [...])] for info.tags
    pub tags: Vec<LitStr>,
    /// Extensions on the document root, from `extensions(...)`
    pub extensions: Vec<ExtensionMeta>,
    /// Extensions on the Info object, from `info_extensions(...)`
    pub info_extensions: Vec<ExtensionMeta>,
    /// Schemes declared with #[asyncapi_security_scheme(...)], becoming
    /// components.securitySchemes
    pub security_schemes: Vec<SecuritySchemeMeta>,
}

/// A tag declared with `#[asyncapi_tag(name = "...", description = "...")]`
#[derive(Debug, Clone)]
pub struct TagMeta {
    pub name: String,
    pub description: Option<String>,
    /// Specification extensions from `extensions("x-..." = ...)`
    pub extensions: Vec<ExtensionMeta>,
}

/// Server metadata
#[derive(Debug, Clone)]
pub struct ServerMeta {
    pub name: String,
    pub host: String,
    pub protocol: String,
    pub pathname: Option<String>,
    pub description: Option<String>,
    pub variables: Vec<ServerVariableMeta>,
    pub mqtt: Option<MqttServerBindingsMeta>,
    pub tags: Vec<LitStr>,
    /// Security scheme names from `security = [...]`
    pub security: Vec<LitStr>,
    /// Specification extensions from `extensions("x-..." = ...)`
    pub extensions: Vec<ExtensionMeta>,
}

#[derive(Debug, Clone)]
pub struct LastWillMeta {
    pub topic: String,
    pub qos: u8,
    pub retain: bool,
    pub message: String,
}

#[derive(Debug, Clone)]
pub enum MqttBindingNumValueMeta {
    Value(u32),
    Reference(Path),
}

#[derive(Debug, Clone)]
pub struct MqttServerBindingsMeta {
    pub client_id: Option<String>,
    pub clean_session: Option<bool>,
    pub last_will: Option<LastWillMeta>,
    pub keep_alive: Option<u32>,
    pub session_expiry_interval: Option<MqttBindingNumValueMeta>,
    pub maximum_packet_size: Option<MqttBindingNumValueMeta>,
    pub binding_version: Option<String>,
}

/// Server variable metadata
#[derive(Debug, Clone)]
pub struct ServerVariableMeta {
    pub name: String,
    pub description: Option<String>,
    pub default: Option<String>,
    pub enum_values: Vec<String>,
    pub examples: Vec<String>,
    /// Specification extensions from `extensions("x-..." = ...)`
    pub extensions: Vec<ExtensionMeta>,
}

/// Channel metadata
#[derive(Debug, Clone)]
pub struct ChannelMeta {
    pub name: String,
    pub address: Option<String>,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub parameters: Vec<ParameterMeta>,
    pub tags: Vec<LitStr>,
    /// Specification extensions from `extensions("x-..." = ...)`
    pub extensions: Vec<ExtensionMeta>,
}

/// Channel parameter metadata
#[derive(Debug, Clone)]
pub struct ParameterMeta {
    pub name: String,
    pub description: Option<String>,
    pub default: Option<String>,
    pub enum_values: Vec<String>,
    pub examples: Vec<String>,
    pub location: Option<String>,
    /// Specification extensions from `extensions("x-..." = ...)`
    pub extensions: Vec<ExtensionMeta>,
}

/// Operation metadata
#[derive(Debug, Clone)]
pub struct OperationMeta {
    pub name: String,
    pub action: String, // "send" or "receive"
    pub channel: String,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub messages: Vec<Path>,
    pub mqtt: Option<OperationMqttBindingsMeta>,
    pub reply: Option<OperationReplyMeta>,
    pub tags: Vec<LitStr>,
    /// Security scheme names from `security = [...]`
    pub security: Vec<LitStr>,
    /// Specification extensions from `extensions("x-..." = ...)`
    pub extensions: Vec<ExtensionMeta>,
}

/// Reply metadata from `reply(...)` inside `#[asyncapi_operation(...)]`
#[derive(Debug, Clone, Default)]
pub struct OperationReplyMeta {
    pub channel: Option<String>,
    pub address: Option<ReplyAddressMeta>,
    pub messages: Vec<Path>,
    /// Specification extensions from `extensions("x-..." = ...)`
    pub extensions: Vec<ExtensionMeta>,
}

/// Reply address metadata from `address(...)` inside `reply(...)`
#[derive(Debug, Clone)]
pub struct ReplyAddressMeta {
    pub location: String,
    pub description: Option<String>,
    /// Specification extensions from `extensions("x-..." = ...)`
    pub extensions: Vec<ExtensionMeta>,
}

#[derive(Debug, Clone)]
pub struct OperationMqttBindingsMeta {
    pub qos: Option<u8>,
    pub retain: Option<bool>,
    pub message_expiry_interval: Option<MqttBindingNumValueMeta>,
    pub binding_version: Option<String>,
}

fn parse_mqtt_binding_value(
    expr: syn::Expr,
) -> Result<Option<MqttBindingNumValueMeta>, syn::Error> {
    match expr {
        syn::Expr::Lit(expr_lit) => match expr_lit.lit {
            syn::Lit::Int(s) => Ok(Some(MqttBindingNumValueMeta::Value(s.base10_parse()?))),
            _ => Ok(None),
        },
        syn::Expr::Path(expr_path) => Ok(Some(MqttBindingNumValueMeta::Reference(expr_path.path))),
        _ => Ok(None),
    }
}

/// Extract asyncapi spec metadata from `#[asyncapi(...)]` attributes.
///
/// Returns an error when any `#[asyncapi_*(...)]` attribute is malformed so the
/// derive macro can surface it as a compile error rather than silently dropping
/// the offending server/channel/operation/binding.
pub fn extract_asyncapi_spec_meta(attrs: &[Attribute]) -> syn::Result<AsyncApiSpecMeta> {
    let mut meta = AsyncApiSpecMeta::default();

    for attr in attrs {
        if attr.path().is_ident("asyncapi") {
            // Parse main asyncapi attributes
            attr.parse_nested_meta(|nested| {
                if nested.path.is_ident("title") {
                    let value = nested.value()?;
                    let s: syn::LitStr = value.parse()?;
                    meta.title = Some(s.value());
                } else if nested.path.is_ident("version") {
                    let value = nested.value()?;
                    let s: syn::LitStr = value.parse()?;
                    meta.version = Some(s.value());
                } else if nested.path.is_ident("description") {
                    let value = nested.value()?;
                    let s: syn::LitStr = value.parse()?;
                    meta.description = Some(s.value());
                } else if nested.path.is_ident("tags") {
                    meta.tags = extract_name_refs(&nested)?;
                } else if nested.path.is_ident("extensions") {
                    parse_extensions_into(&nested, &mut meta.extensions)?;
                } else if nested.path.is_ident("info_extensions") {
                    parse_extensions_into(&nested, &mut meta.info_extensions)?;
                }
                Ok(())
            })?;
        } else if attr.path().is_ident("asyncapi_tag") {
            meta.tag_defs.push(extract_tag_def(attr)?);
        } else if attr.path().is_ident("asyncapi_security_scheme") {
            let scheme = extract_security_scheme(attr)?;
            if meta.security_schemes.iter().any(|s| s.name == scheme.name) {
                return Err(syn::Error::new_spanned(
                    attr,
                    format!("security scheme \"{}\" is declared twice", scheme.name),
                ));
            }
            meta.security_schemes.push(scheme);
        } else if attr.path().is_ident("asyncapi_server") {
            // Parse server attributes
            if let Some(server) = extract_server(attr)? {
                meta.servers.push(server);
            }
        } else if attr.path().is_ident("asyncapi_channel") {
            // Parse channel attributes
            if let Some(channel) = extract_channel(attr)? {
                meta.channels.push(channel);
            }
        } else if attr.path().is_ident("asyncapi_operation") {
            // Parse operation attributes
            if let Some(operation) = extract_operation(attr)? {
                meta.operations.push(operation);
            }
        } else if attr.path().is_ident("asyncapi_messages") {
            // Parse message type references
            meta.message_types.extend(extract_message_types(attr)?);
        }
    }

    Ok(meta)
}

/// Extract message type paths from `#[asyncapi_messages(...)]` attribute
fn extract_message_types(attr: &Attribute) -> syn::Result<Vec<Path>> {
    use syn::Token;
    use syn::punctuated::Punctuated;

    // Parse comma-separated list of type paths (e.g., super::messages::Operation, MyType)
    let types = attr.parse_args_with(Punctuated::<syn::Type, Token![,]>::parse_terminated)?;
    types
        .into_iter()
        .map(|ty| message_type_path(ty, "asyncapi_messages"))
        .collect()
}

/// Extract server metadata from `#[asyncapi_server(...)]` attribute
fn extract_server(attr: &Attribute) -> syn::Result<Option<ServerMeta>> {
    let mut security = Vec::new();
    let mut extensions = Vec::new();
    let mut name = None;
    let mut tags = Vec::new();
    let mut host = None;
    let mut protocol = None;
    let mut pathname = None;
    let mut description = None;
    let mut variables = Vec::new();
    let mut mqtt = None;

    attr.parse_nested_meta(|nested| {
        if nested.path.is_ident("name") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            name = Some(s.value());
        } else if nested.path.is_ident("host") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            host = Some(s.value());
        } else if nested.path.is_ident("protocol") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            protocol = Some(s.value());
        } else if nested.path.is_ident("pathname") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            pathname = Some(s.value());
        } else if nested.path.is_ident("description") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            description = Some(s.value());
        } else if nested.path.is_ident("variable") {
            // Parse nested variable(...) attribute
            if let Some(var) = extract_server_variable(&nested)? {
                variables.push(var);
            }
        } else if nested.path.is_ident("mqtt") {
            if let Some(var) = extract_mqtt_server_bindings(&nested)? {
                mqtt = Some(var);
            }
        } else if nested.path.is_ident("tags") {
            tags = extract_name_refs(&nested)?;
        } else if nested.path.is_ident("security") {
            security = extract_name_refs(&nested)?;
        } else if nested.path.is_ident("extensions") {
            parse_extensions_into(&nested, &mut extensions)?;
        }
        Ok(())
    })?;

    // Require name, host, and protocol
    let (Some(name), Some(host), Some(protocol)) = (name, host, protocol) else {
        return Ok(None);
    };
    Ok(Some(ServerMeta {
        name,
        host,
        protocol,
        pathname,
        description,
        variables,
        mqtt,
        tags,
        security,
        extensions,
    }))
}

fn extract_mqtt_server_bindings(
    nested: &syn::meta::ParseNestedMeta,
) -> syn::Result<Option<MqttServerBindingsMeta>> {
    let mut client_id: Option<String> = None;
    let mut clean_session: Option<bool> = None;
    let mut keep_alive = None;
    let mut session_expiry_interval = None;
    let mut maximum_packet_size = None;
    let mut binding_version: Option<String> = None;

    let mut last_will: Option<LastWillMeta> = None;

    nested.parse_nested_meta(|inner| {
        if inner.path.is_ident("client_id") {
            let value = inner.value()?;
            let s: syn::LitStr = value.parse()?;
            client_id = Some(s.value());
        } else if inner.path.is_ident("clean_session") {
            let value = inner.value()?;
            let s: syn::LitBool = value.parse()?;
            clean_session = Some(s.value());
        } else if inner.path.is_ident("keep_alive") {
            let value = inner.value()?;
            let s: syn::LitInt = value.parse()?;
            keep_alive = Some(s.base10_parse()?);
        } else if inner.path.is_ident("session_expiry_interval") {
            let v = inner.value()?;
            let expr: syn::Expr = v.parse()?;
            session_expiry_interval = parse_mqtt_binding_value(expr)?;
        } else if inner.path.is_ident("maximum_packet_size") {
            let v = inner.value()?;
            let expr: syn::Expr = v.parse()?;
            maximum_packet_size = parse_mqtt_binding_value(expr)?;
        } else if inner.path.is_ident("binding_version") {
            let value = inner.value()?;
            let s: syn::LitStr = value.parse()?;
            binding_version = Some(s.value());
        } else if inner.path.is_ident("last_will") {
            let mut topic: Option<String> = None;
            let mut qos: Option<u8> = None;
            let mut message: Option<String> = None;
            let mut retain: Option<bool> = None;

            inner.parse_nested_meta(|meta| {
                if meta.path.is_ident("topic") {
                    let value = meta.value()?;
                    let s: syn::LitStr = value.parse()?;
                    topic = Some(s.value());
                } else if meta.path.is_ident("qos") {
                    let value = meta.value()?;
                    let v: syn::LitInt = value.parse()?;
                    qos = Some(v.base10_parse()?);
                } else if meta.path.is_ident("message") {
                    let value = meta.value()?;
                    let s: syn::LitStr = value.parse()?;
                    message = Some(s.value());
                } else if meta.path.is_ident("retain") {
                    let value = meta.value()?;
                    let b: syn::LitBool = value.parse()?;
                    retain = Some(b.value());
                }

                Ok(())
            })?;

            last_will = Some(LastWillMeta {
                topic: topic
                    .ok_or_else(|| syn::Error::new_spanned(&inner.path, "missing topic"))?,
                qos: qos.ok_or_else(|| syn::Error::new_spanned(&inner.path, "missing qos"))?,
                message: message
                    .ok_or_else(|| syn::Error::new_spanned(&inner.path, "missing message"))?,
                retain: retain
                    .ok_or_else(|| syn::Error::new_spanned(&inner.path, "missing retain"))?,
            });
        }

        Ok(())
    })?;

    Ok(Some(MqttServerBindingsMeta {
        client_id,
        clean_session,
        binding_version,
        last_will,
        keep_alive,
        maximum_packet_size,
        session_expiry_interval,
    }))
}

/// Extract server variable from nested meta (called from within parse_nested_meta)
fn extract_server_variable(
    nested: &syn::meta::ParseNestedMeta,
) -> syn::Result<Option<ServerVariableMeta>> {
    let mut extensions = Vec::new();
    let mut name = None;
    let mut description = None;
    let mut default = None;
    let mut enum_values = Vec::new();
    let mut examples = Vec::new();

    nested.parse_nested_meta(|inner| {
        if inner.path.is_ident("name") {
            let value = inner.value()?;
            let s: syn::LitStr = value.parse()?;
            name = Some(s.value());
        } else if inner.path.is_ident("description") {
            let value = inner.value()?;
            let s: syn::LitStr = value.parse()?;
            description = Some(s.value());
        } else if inner.path.is_ident("default") {
            let value = inner.value()?;
            let s: syn::LitStr = value.parse()?;
            default = Some(s.value());
        } else if inner.path.is_ident("enum_values") {
            // Parse array of strings: enum_values = ["val1", "val2"]
            let _ = inner.value()?; // Consume the equals sign
            let content;
            syn::bracketed!(content in inner.input);
            let values: syn::punctuated::Punctuated<syn::LitStr, syn::Token![,]> =
                content.parse_terminated(|stream| stream.parse(), syn::Token![,])?;
            enum_values = values.iter().map(|lit| lit.value()).collect();
        } else if inner.path.is_ident("examples") {
            // Parse array of strings: examples = ["val1", "val2"]
            let _ = inner.value()?; // Consume the equals sign
            let content;
            syn::bracketed!(content in inner.input);
            let values: syn::punctuated::Punctuated<syn::LitStr, syn::Token![,]> =
                content.parse_terminated(|stream| stream.parse(), syn::Token![,])?;
            examples = values.iter().map(|lit| lit.value()).collect();
        } else if inner.path.is_ident("extensions") {
            parse_extensions_into(&inner, &mut extensions)?;
        }
        Ok(())
    })?;

    let Some(name) = name else {
        return Ok(None);
    };
    Ok(Some(ServerVariableMeta {
        name,
        description,
        default,
        enum_values,
        examples,
        extensions,
    }))
}

/// Extract channel metadata from `#[asyncapi_channel(...)]` attribute
fn extract_channel(attr: &Attribute) -> syn::Result<Option<ChannelMeta>> {
    let mut extensions = Vec::new();
    let mut name = None;
    let mut tags = Vec::new();
    let mut address = None;
    let mut title = None;
    let mut summary = None;
    let mut description = None;
    let mut parameters = Vec::new();

    attr.parse_nested_meta(|nested| {
        if nested.path.is_ident("name") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            name = Some(s.value());
        } else if nested.path.is_ident("address") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            address = Some(s.value());
        } else if nested.path.is_ident("title") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            title = Some(s.value());
        } else if nested.path.is_ident("summary") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            summary = Some(s.value());
        } else if nested.path.is_ident("description") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            description = Some(s.value());
        } else if nested.path.is_ident("parameter") {
            // Parse nested parameter(...) attribute
            if let Some(param) = extract_channel_parameter(&nested)? {
                parameters.push(param);
            }
        } else if nested.path.is_ident("tags") {
            tags = extract_name_refs(&nested)?;
        } else if nested.path.is_ident("extensions") {
            parse_extensions_into(&nested, &mut extensions)?;
        }
        Ok(())
    })?;

    // Require name
    let Some(name) = name else {
        return Ok(None);
    };
    Ok(Some(ChannelMeta {
        name,
        address,
        title,
        summary,
        description,
        parameters,
        tags,
        extensions,
    }))
}

/// Extract channel parameter from nested meta (called from within parse_nested_meta)
fn extract_channel_parameter(
    nested: &syn::meta::ParseNestedMeta,
) -> syn::Result<Option<ParameterMeta>> {
    let mut extensions = Vec::new();
    let mut name = None;
    let mut description = None;
    let mut default = None;
    let mut enum_values = Vec::new();
    let mut examples = Vec::new();
    let mut location = None;

    nested.parse_nested_meta(|inner| {
        if inner.path.is_ident("name") {
            let value = inner.value()?;
            let s: syn::LitStr = value.parse()?;
            name = Some(s.value());
        } else if inner.path.is_ident("description") {
            let value = inner.value()?;
            let s: syn::LitStr = value.parse()?;
            description = Some(s.value());
        } else if inner.path.is_ident("default") {
            let value = inner.value()?;
            let s: syn::LitStr = value.parse()?;
            default = Some(s.value());
        } else if inner.path.is_ident("enum_values") {
            let _ = inner.value()?;
            let content;
            syn::bracketed!(content in inner.input);
            let values: syn::punctuated::Punctuated<syn::LitStr, syn::Token![,]> =
                content.parse_terminated(|stream| stream.parse(), syn::Token![,])?;
            enum_values = values.iter().map(|lit| lit.value()).collect();
        } else if inner.path.is_ident("examples") {
            let _ = inner.value()?;
            let content;
            syn::bracketed!(content in inner.input);
            let values: syn::punctuated::Punctuated<syn::LitStr, syn::Token![,]> =
                content.parse_terminated(|stream| stream.parse(), syn::Token![,])?;
            examples = values.iter().map(|lit| lit.value()).collect();
        } else if inner.path.is_ident("location") {
            let value = inner.value()?;
            let s: syn::LitStr = value.parse()?;
            location = Some(s.value());
        } else if inner.path.is_ident("extensions") {
            parse_extensions_into(&inner, &mut extensions)?;
        }
        Ok(())
    })?;

    let Some(name) = name else {
        return Ok(None);
    };
    Ok(Some(ParameterMeta {
        name,
        description,
        default,
        enum_values,
        examples,
        location,
        extensions,
    }))
}

fn extract_mqtt_operation_bindings(
    nested: &syn::meta::ParseNestedMeta,
) -> syn::Result<Option<OperationMqttBindingsMeta>> {
    let mut qos = None;
    let mut retain = None;
    let mut message_expiry_interval = None;
    let mut binding_version = None;

    nested.parse_nested_meta(|inner| {
        if inner.path.is_ident("qos") {
            let value = inner.value()?;
            let s: syn::LitInt = value.parse()?;
            qos = Some(s.base10_parse()?);
        } else if inner.path.is_ident("retain") {
            let value = inner.value()?;
            let s: syn::LitBool = value.parse()?;
            retain = Some(s.value());
        } else if inner.path.is_ident("message_expiry_interval") {
            let value = inner.value()?;
            let expr: syn::Expr = value.parse()?;
            message_expiry_interval = parse_mqtt_binding_value(expr)?;
        } else if inner.path.is_ident("binding_version") {
            let value = inner.value()?;
            let s: LitStr = value.parse()?;
            binding_version = Some(s.value());
        }
        Ok(())
    })?;

    Ok(Some(OperationMqttBindingsMeta {
        qos,
        retain,
        message_expiry_interval,
        binding_version,
    }))
}

/// Extract operation metadata from `#[asyncapi_operation(...)]` attribute
fn extract_operation(attr: &Attribute) -> syn::Result<Option<OperationMeta>> {
    let mut security = Vec::new();
    let mut extensions = Vec::new();
    use syn::Token;
    use syn::punctuated::Punctuated;

    let mut name = None;
    let mut tags = Vec::new();
    let mut action = None;
    let mut channel = None;
    let mut title = None;
    let mut summary = None;
    let mut description = None;
    let mut messages = Vec::new();
    let mut mqtt = None;
    let mut reply = None;

    attr.parse_nested_meta(|nested| {
        if nested.path.is_ident("name") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            name = Some(s.value());
        } else if nested.path.is_ident("action") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            action = Some(s.value());
        } else if nested.path.is_ident("channel") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            channel = Some(s.value());
        } else if nested.path.is_ident("title") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            title = Some(s.value());
        } else if nested.path.is_ident("summary") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            summary = Some(s.value());
        } else if nested.path.is_ident("description") {
            let value = nested.value()?;
            let s: syn::LitStr = value.parse()?;
            description = Some(s.value());
        } else if nested.path.is_ident("messages") {
            // Parse array of type paths: messages = [Type1, Type2, ...]
            let _ = nested.value()?; // Parse the equals sign and prepare for value parsing
            let content;
            syn::bracketed!(content in nested.input);
            let types: Punctuated<syn::Type, Token![,]> =
                content.parse_terminated(|stream| stream.parse(), Token![,])?;
            messages = types
                .into_iter()
                .map(|ty| message_type_path(ty, "messages"))
                .collect::<syn::Result<Vec<_>>>()?;
        } else if nested.path.is_ident("mqtt") {
            mqtt = extract_mqtt_operation_bindings(&nested)?;
        } else if nested.path.is_ident("reply") {
            reply = Some(extract_operation_reply(&nested)?);
        } else if nested.path.is_ident("tags") {
            tags = extract_name_refs(&nested)?;
        } else if nested.path.is_ident("security") {
            security = extract_name_refs(&nested)?;
        } else if nested.path.is_ident("extensions") {
            parse_extensions_into(&nested, &mut extensions)?;
        }
        Ok(())
    })?;

    // Require name, action, and channel
    let (Some(name), Some(action), Some(channel)) = (name, action, channel) else {
        return Ok(None);
    };
    Ok(Some(OperationMeta {
        name,
        action,
        channel,
        title,
        summary,
        description,
        messages,
        mqtt,
        reply,
        tags,
        security,
        extensions,
    }))
}

/// Extract `reply(...)` from nested meta (called from within parse_nested_meta)
///
/// Mirrors the AsyncAPI 3.0 Operation Reply Object:
/// `reply(channel = "...", address(location = "...", description = "..."), messages = [Type, ...])`
fn extract_operation_reply(nested: &syn::meta::ParseNestedMeta) -> syn::Result<OperationReplyMeta> {
    let mut extensions = Vec::new();
    use syn::Token;
    use syn::punctuated::Punctuated;

    let mut channel = None;
    let mut address = None;
    let mut messages = Vec::new();

    nested.parse_nested_meta(|inner| {
        if inner.path.is_ident("channel") {
            let value = inner.value()?;
            let s: LitStr = value.parse()?;
            channel = Some(s.value());
        } else if inner.path.is_ident("address") {
            address = Some(extract_reply_address(&inner)?);
        } else if inner.path.is_ident("messages") {
            let _ = inner.value()?;
            let content;
            syn::bracketed!(content in inner.input);
            let types: Punctuated<syn::Type, Token![,]> =
                content.parse_terminated(|stream| stream.parse(), Token![,])?;
            messages = types
                .into_iter()
                .map(|ty| message_type_path(ty, "reply messages"))
                .collect::<syn::Result<Vec<_>>>()?;
        } else if inner.path.is_ident("extensions") {
            parse_extensions_into(&inner, &mut extensions)?;
        }
        Ok(())
    })?;

    // The spec requires at least one of address or channel for a reply to mean
    // anything; messages alone have nowhere to be sent.
    if channel.is_none() && address.is_none() {
        return Err(syn::Error::new(
            nested.path.span(),
            "`reply(...)` requires at least one of `channel = \"...\"` or `address(location = \"...\")`",
        ));
    }

    Ok(OperationReplyMeta {
        channel,
        address,
        messages,
        extensions,
    })
}

/// Extract `address(...)` from nested meta inside `reply(...)`
fn extract_reply_address(nested: &syn::meta::ParseNestedMeta) -> syn::Result<ReplyAddressMeta> {
    let mut extensions = Vec::new();
    let mut location = None;
    let mut description = None;

    nested.parse_nested_meta(|inner| {
        if inner.path.is_ident("location") {
            let value = inner.value()?;
            let s: LitStr = value.parse()?;
            location = Some(s.value());
        } else if inner.path.is_ident("description") {
            let value = inner.value()?;
            let s: LitStr = value.parse()?;
            description = Some(s.value());
        } else if inner.path.is_ident("extensions") {
            parse_extensions_into(&inner, &mut extensions)?;
        }
        Ok(())
    })?;

    let Some(location) = location else {
        return Err(syn::Error::new(
            nested.path.span(),
            "`address(...)` requires `location = \"...\"`, e.g. `location = \"$message.header#/replyTo\"`",
        ));
    };

    Ok(ReplyAddressMeta {
        location,
        description,
        extensions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;
    use syn::parse_quote;

    #[test]
    fn test_extract_title_and_version() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(title = "Chat API", version = "1.0.0")]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.title, Some("Chat API".to_string()));
        assert_eq!(meta.version, Some("1.0.0".to_string()));
        assert_eq!(meta.description, None);
    }

    #[test]
    fn test_extract_with_description() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(
                title = "My API",
                version = "2.0.0",
                description = "A great API"
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.title, Some("My API".to_string()));
        assert_eq!(meta.version, Some("2.0.0".to_string()));
        assert_eq!(meta.description, Some("A great API".to_string()));
    }

    #[test]
    fn test_extract_none() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[derive(Debug)]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.title, None);
        assert_eq!(meta.version, None);
        assert_eq!(meta.description, None);
    }

    #[test]
    fn test_extract_server() {
        let attrs: Vec<Attribute> = vec![
            parse_quote! { #[asyncapi(title = "API", version = "1.0.0")] },
            parse_quote! { #[asyncapi_server(name = "production", host = "api.example.com", protocol = "wss")] },
        ];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.servers.len(), 1);
        assert_eq!(meta.servers[0].name, "production");
        assert_eq!(meta.servers[0].host, "api.example.com");
        assert_eq!(meta.servers[0].protocol, "wss");
        assert_eq!(meta.servers[0].description, None);
    }

    #[test]
    fn test_extract_server_with_description() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_server(
                name = "dev",
                host = "localhost:8080",
                protocol = "ws",
                description = "Development server"
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.servers.len(), 1);
        assert_eq!(
            meta.servers[0].description,
            Some("Development server".to_string())
        );
    }

    #[test]
    fn test_extract_channel() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_channel(name = "chat", address = "/ws/chat")]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.channels.len(), 1);
        assert_eq!(meta.channels[0].name, "chat");
        assert_eq!(meta.channels[0].address, Some("/ws/chat".to_string()));
    }

    #[test]
    fn test_mqtt_server_last_will_missing_field_errors() {
        // `last_will` requires topic, qos, message and retain. Omitting one must
        // surface as an error instead of being silently dropped.
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_server(
                name = "s",
                host = "h",
                protocol = "mqtt",
                mqtt(last_will(topic = "t"))
            )]
        }];

        assert!(extract_asyncapi_spec_meta(&attrs).is_err());
    }

    #[test]
    fn test_malformed_operation_binding_errors() {
        // qos expects an integer literal; a string is invalid.
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(
                name = "op",
                action = "send",
                channel = "chat",
                mqtt(qos = "high")
            )]
        }];

        assert!(extract_asyncapi_spec_meta(&attrs).is_err());
    }

    #[test]
    fn test_extract_operation() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(name = "sendMessage", action = "send", channel = "chat")]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.operations.len(), 1);
        assert_eq!(meta.operations[0].name, "sendMessage");
        assert_eq!(meta.operations[0].action, "send");
        assert_eq!(meta.operations[0].channel, "chat");
    }

    #[test]
    fn test_operation_messages_accepts_qualified_paths() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(
                name = "sendMessage",
                action = "send",
                channel = "chat",
                messages = [Plain, crate::msgs::Nested]
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        let messages = &meta.operations[0].messages;
        assert_eq!(messages.len(), 2);
        assert_eq!(
            quote!(#(#messages),*).to_string(),
            "Plain , crate :: msgs :: Nested"
        );
    }

    #[test]
    fn test_extract_operation_reply() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(
                name = "askQuestion",
                action = "send",
                channel = "ask",
                reply(
                    channel = "answers",
                    address(location = "$message.header#/replyTo", description = "Where to answer"),
                    messages = [AnswerMsg]
                )
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        let reply = meta.operations[0].reply.clone().unwrap();

        assert_eq!(reply.channel.as_deref(), Some("answers"));
        let address = reply.address.unwrap();
        assert_eq!(address.location, "$message.header#/replyTo");
        assert_eq!(address.description.as_deref(), Some("Where to answer"));
        assert_eq!(reply.messages.len(), 1);
    }

    #[test]
    fn test_reply_requires_channel_or_address() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(
                name = "askQuestion",
                action = "send",
                channel = "ask",
                reply(messages = [AnswerMsg])
            )]
        }];

        let err = extract_asyncapi_spec_meta(&attrs).unwrap_err();
        assert!(
            err.to_string().contains("requires at least one of"),
            "got: {err}"
        );
    }

    #[test]
    fn test_reply_address_requires_location() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(
                name = "askQuestion",
                action = "send",
                channel = "ask",
                reply(address(description = "no location given"))
            )]
        }];

        let err = extract_asyncapi_spec_meta(&attrs).unwrap_err();
        assert!(err.to_string().contains("requires `location"), "got: {err}");
    }

    #[test]
    fn test_reply_messages_reject_generic_types() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(
                name = "askQuestion",
                action = "send",
                channel = "ask",
                reply(channel = "answers", messages = [Option<AnswerMsg>])
            )]
        }];

        let err = extract_asyncapi_spec_meta(&attrs).unwrap_err();
        assert!(
            err.to_string().contains("does not support generic types"),
            "got: {err}"
        );
    }

    #[test]
    fn test_operation_messages_rejects_generic_types() {
        // #23: a generic type used to fail as "comparison operators cannot be
        // chained" plus "proc-macro derive produced unparsable tokens".
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(
                name = "sendMessage",
                action = "send",
                channel = "chat",
                messages = [Option<Msg>]
            )]
        }];

        let err = extract_asyncapi_spec_meta(&attrs).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("does not support generic types"), "got: {msg}");
        assert!(
            msg.contains("Option"),
            "error should name the type; got: {msg}"
        );
    }

    #[test]
    fn test_asyncapi_messages_rejects_generic_types() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_messages(Vec<Msg>)]
        }];

        let err = extract_asyncapi_spec_meta(&attrs).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("does not support generic types"), "got: {msg}");
        assert!(
            msg.contains("Vec"),
            "error should name the type; got: {msg}"
        );
    }

    #[test]
    fn test_operation_messages_rejects_non_path_types() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(
                name = "sendMessage",
                action = "send",
                channel = "chat",
                messages = [&'static str]
            )]
        }];

        let err = extract_asyncapi_spec_meta(&attrs).unwrap_err();
        assert!(
            err.to_string().contains("expects a type path"),
            "got: {err}"
        );
    }

    #[test]
    fn test_extract_tag_definitions_and_references() {
        let attrs: Vec<Attribute> = vec![
            parse_quote! { #[asyncapi(title = "T", version = "1.0.0", tags = ["public"])] },
            parse_quote! { #[asyncapi_tag(name = "public", description = "Public surface")] },
            parse_quote! { #[asyncapi_tag(name = "chat")] },
            parse_quote! { #[asyncapi_channel(name = "chat", address = "/chat", tags = ["chat"])] },
            parse_quote! {
                #[asyncapi_operation(
                    name = "send",
                    action = "send",
                    channel = "chat",
                    tags = ["chat", "public"]
                )]
            },
        ];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();

        assert_eq!(meta.tag_defs.len(), 2);
        assert_eq!(meta.tag_defs[0].name, "public");
        assert_eq!(
            meta.tag_defs[0].description.as_deref(),
            Some("Public surface")
        );
        assert_eq!(meta.tag_defs[1].name, "chat");
        assert!(meta.tag_defs[1].description.is_none());

        let values = |lits: &[LitStr]| lits.iter().map(LitStr::value).collect::<Vec<_>>();
        assert_eq!(values(&meta.tags), ["public"]);
        assert_eq!(values(&meta.channels[0].tags), ["chat"]);
        assert_eq!(values(&meta.operations[0].tags), ["chat", "public"]);
    }

    #[test]
    fn test_tag_definition_requires_name() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_tag(description = "no name given")]
        }];

        let err = extract_asyncapi_spec_meta(&attrs).unwrap_err();
        assert!(err.to_string().contains("requires `name"), "got: {err}");
    }

    #[test]
    fn test_extract_operation_with_mqtt_binding() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(name = "sendMessage", action = "send", channel = "chat", mqtt(qos = 1, retain = true))]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.operations.len(), 1);
        assert_eq!(meta.operations[0].name, "sendMessage");
        assert_eq!(meta.operations[0].action, "send");
        assert_eq!(meta.operations[0].channel, "chat");

        assert!(meta.operations[0].mqtt.is_some());
        let mqtt = meta.operations[0].mqtt.clone().unwrap();
        assert_eq!(mqtt.qos, Some(1));
        assert!(mqtt.retain.unwrap());
        assert!(mqtt.binding_version.is_none());
        assert!(mqtt.message_expiry_interval.is_none());
    }

    #[test]
    fn test_extract_multiple_components() {
        let attrs: Vec<Attribute> = vec![
            parse_quote! { #[asyncapi(title = "Chat API", version = "1.0.0")] },
            parse_quote! { #[asyncapi_server(name = "prod", host = "api.example.com", protocol = "wss")] },
            parse_quote! { #[asyncapi_channel(name = "chat", address = "/ws/chat")] },
            parse_quote! { #[asyncapi_operation(name = "send", action = "send", channel = "chat")] },
            parse_quote! { #[asyncapi_operation(name = "receive", action = "receive", channel = "chat")] },
        ];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.title, Some("Chat API".to_string()));
        assert_eq!(meta.servers.len(), 1);
        assert_eq!(meta.channels.len(), 1);
        assert_eq!(meta.operations.len(), 2);
    }

    #[test]
    fn test_extract_message_types() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_messages(ChatMessage, UserMessage, SystemMessage)]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.message_types.len(), 3);
        let path0 = &meta.message_types[0];
        let path1 = &meta.message_types[1];
        let path2 = &meta.message_types[2];
        assert_eq!(quote!(#path0).to_string(), "ChatMessage");
        assert_eq!(quote!(#path1).to_string(), "UserMessage");
        assert_eq!(quote!(#path2).to_string(), "SystemMessage");
    }

    #[test]
    fn test_extract_single_message_type() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_messages(ChatMessage)]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.message_types.len(), 1);
        let path0 = &meta.message_types[0];
        assert_eq!(quote!(#path0).to_string(), "ChatMessage");
    }

    #[test]
    fn test_extract_message_types_with_module_paths() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_messages(super::messages::Operation, crate::OperationResponse)]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.message_types.len(), 2);
        let path0 = &meta.message_types[0];
        let path1 = &meta.message_types[1];
        assert_eq!(quote!(#path0).to_string(), "super :: messages :: Operation");
        assert_eq!(quote!(#path1).to_string(), "crate :: OperationResponse");
    }

    #[test]
    fn test_extract_server_with_variables() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_server(
                name = "production",
                host = "api.enlightenhq.com",
                protocol = "wss",
                pathname = "/api/ws/{userId}",
                variable(name = "userId", description = "Authenticated user ID", examples = ["12", "13"])
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.servers.len(), 1);
        let server = &meta.servers[0];
        assert_eq!(server.name, "production");
        assert_eq!(server.host, "api.enlightenhq.com");
        assert_eq!(server.protocol, "wss");
        assert_eq!(server.pathname, Some("/api/ws/{userId}".to_string()));

        assert_eq!(server.variables.len(), 1);
        let var = &server.variables[0];
        assert_eq!(var.name, "userId");
        assert_eq!(var.description, Some("Authenticated user ID".to_string()));
        assert_eq!(var.examples, vec!["12".to_string(), "13".to_string()]);
    }

    #[test]
    fn test_extract_server_with_multiple_variables() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_server(
                name = "staging",
                host = "staging.example.com",
                protocol = "wss",
                pathname = "/api/{version}/ws/{userId}",
                variable(name = "version", description = "API version", enum_values = ["v1", "v2"], default = "v2"),
                variable(name = "userId", description = "User ID", examples = ["12", "13"])
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.servers.len(), 1);
        let server = &meta.servers[0];
        assert_eq!(server.variables.len(), 2);

        let var0 = &server.variables[0];
        assert_eq!(var0.name, "version");
        assert_eq!(var0.enum_values, vec!["v1".to_string(), "v2".to_string()]);
        assert_eq!(var0.default, Some("v2".to_string()));

        let var1 = &server.variables[1];
        assert_eq!(var1.name, "userId");
        assert_eq!(var1.examples, vec!["12".to_string(), "13".to_string()]);
    }

    #[test]
    fn test_extract_server_with_mqtt_bindings() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_server(
                name = "staging",
                host = "staging.example.com",
                protocol = "wss",
                pathname = "/api/{version}/ws/{userId}",
                mqtt(
                    client_id = "abc",
                )
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        let server = &meta.servers[0];

        let mqtt = &server.mqtt;

        assert!(mqtt.is_some());
        let mqtt = mqtt.clone().unwrap();
        assert_eq!(mqtt.client_id, Some("abc".to_string()));
    }

    #[test]
    fn test_extract_channel_with_parameters() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_channel(
                name = "rtMessaging",
                address = "/api/ws/{userId}",
                parameter(name = "userId", description = "User ID for this WebSocket connection", examples = ["42", "100"])
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.channels.len(), 1);
        let channel = &meta.channels[0];
        assert_eq!(channel.name, "rtMessaging");
        assert_eq!(channel.address, Some("/api/ws/{userId}".to_string()));

        assert_eq!(channel.parameters.len(), 1);
        let param = &channel.parameters[0];
        assert_eq!(param.name, "userId");
        assert_eq!(
            param.description,
            Some("User ID for this WebSocket connection".to_string())
        );
        assert_eq!(param.examples, vec!["42".to_string(), "100".to_string()]);
    }

    #[test]
    fn test_extract_channel_with_multiple_parameters() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_channel(
                name = "userChannel",
                address = "/api/{version}/ws/{userId}",
                parameter(name = "version", description = "API version", enum_values = ["v1", "v2"], default = "v2"),
                parameter(name = "userId", description = "User ID", examples = ["42"])
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.channels.len(), 1);
        let channel = &meta.channels[0];
        assert_eq!(channel.parameters.len(), 2);

        let param0 = &channel.parameters[0];
        assert_eq!(param0.name, "version");
        assert_eq!(param0.enum_values, vec!["v1".to_string(), "v2".to_string()]);
        assert_eq!(param0.default, Some("v2".to_string()));

        let param1 = &channel.parameters[1];
        assert_eq!(param1.name, "userId");
        assert_eq!(param1.examples, vec!["42".to_string()]);
    }

    #[test]
    fn test_extract_channel_with_description() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_channel(
                name = "events",
                address = "/ws/events",
                description = "Real-time event stream"
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.channels.len(), 1);
        let channel = &meta.channels[0];
        assert_eq!(channel.name, "events");
        assert_eq!(
            channel.description,
            Some("Real-time event stream".to_string())
        );
    }

    #[test]
    fn test_extract_operation_with_description() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(
                name = "sendMessage",
                action = "send",
                channel = "chat",
                description = "Send a chat message"
            )]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.operations.len(), 1);
        let op = &meta.operations[0];
        assert_eq!(op.name, "sendMessage");
        assert_eq!(op.description, Some("Send a chat message".to_string()));
    }

    #[test]
    fn test_extract_operation_with_messages() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(name = "sendMessage", action = "send", channel = "chat", messages = [ChatMessage])]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.operations.len(), 1);
        assert_eq!(meta.operations[0].name, "sendMessage");
        assert_eq!(meta.operations[0].action, "send");
        assert_eq!(meta.operations[0].channel, "chat");
        assert_eq!(meta.operations[0].messages.len(), 1);
        let path0 = &meta.operations[0].messages[0];
        assert_eq!(quote!(#path0).to_string(), "ChatMessage");
    }

    #[test]
    fn test_extract_operation_with_multiple_messages() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(name = "sendMessage", action = "send", channel = "chat", messages = [ChatMessage, SystemMessage])]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.operations.len(), 1);
        assert_eq!(meta.operations[0].messages.len(), 2);
        let path0 = &meta.operations[0].messages[0];
        let path1 = &meta.operations[0].messages[1];
        assert_eq!(quote!(#path0).to_string(), "ChatMessage");
        assert_eq!(quote!(#path1).to_string(), "SystemMessage");
    }

    #[test]
    fn test_extract_operation_with_module_path_messages() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi_operation(name = "sendMessage", action = "send", channel = "chat", messages = [super::messages::ChatMessage, crate::SystemMessage])]
        }];

        let meta = extract_asyncapi_spec_meta(&attrs).unwrap();
        assert_eq!(meta.operations.len(), 1);
        assert_eq!(meta.operations[0].messages.len(), 2);
        let path0 = &meta.operations[0].messages[0];
        let path1 = &meta.operations[0].messages[1];
        assert_eq!(
            quote!(#path0).to_string(),
            "super :: messages :: ChatMessage"
        );
        assert_eq!(quote!(#path1).to_string(), "crate :: SystemMessage");
    }
}
