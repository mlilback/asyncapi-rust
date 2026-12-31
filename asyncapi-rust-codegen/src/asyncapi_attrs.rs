//! Utilities for parsing asyncapi attributes

use crate::extensions::{ExtensionMeta, parse_extensions_into};
use syn::{Attribute, LitStr, Path, Type};

#[derive(Clone, Debug, PartialEq)]
pub enum ResponseTopicMeta {
    Reference(Path),
    Uri(String),
}

impl Default for ResponseTopicMeta {
    fn default() -> Self {
        Self::Uri(String::default())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MqttMessageBindingsMeta {
    pub payload_format_indicator: Option<u8>,
    pub correlation_data: Option<Path>,
    pub content_type: Option<String>,
    pub response_topic: Option<ResponseTopicMeta>,
    pub binding_version: Option<String>,
}

/// `correlation_id(...)` on a message
#[derive(Clone, Debug)]
pub struct CorrelationIdMeta {
    pub location: String,
    pub description: Option<String>,
    pub extensions: Vec<ExtensionMeta>,
}

/// AsyncAPI metadata extracted from attributes
#[derive(Debug, Default, Clone)]
pub struct AsyncApiMeta {
    pub summary: Option<String>,
    pub description: Option<String>,
    pub title: Option<String>,
    pub content_type: Option<String>,
    pub triggers_binary: bool,
    /// Override the message name used in `components.messages` and `asyncapi_message_names()`.
    /// When absent the Rust variant/type identifier is used.
    pub message_name: Option<String>,
    /// Tag names referenced from `tags = [...]`; resolved against the
    /// `#[asyncapi_tag(...)]` declarations on the API struct.
    pub tags: Vec<String>,
    pub mqtt: Option<MqttMessageBindingsMeta>,
    /// Type whose JSON schema describes the application headers
    pub headers: Option<Type>,
    pub correlation_id: Option<CorrelationIdMeta>,
    /// Specification extensions from `extensions("x-..." = ...)`
    pub extensions: Vec<ExtensionMeta>,
}

fn parse_response_topic(expr: syn::Expr) -> Option<ResponseTopicMeta> {
    match expr {
        syn::Expr::Lit(expr_lit) => match expr_lit.lit {
            syn::Lit::Str(s) => Some(ResponseTopicMeta::Uri(s.value())),
            _ => None,
        },
        syn::Expr::Path(expr_path) => Some(ResponseTopicMeta::Reference(expr_path.path)),
        _ => None,
    }
}

/// Whether `expr` is a runtime expression the spec allows:
/// `$message.header#<pointer>` or `$message.payload#<pointer>`, where the
/// pointer is an RFC 6901 JSON Pointer.
///
/// The spec's grammar makes the fragment optional, but its published JSON
/// Schema rejects an expression without one, so it is required here.
fn is_runtime_expression(expr: &str) -> bool {
    let Some(pointer) = expr
        .strip_prefix("$message.header#")
        .or_else(|| expr.strip_prefix("$message.payload#"))
    else {
        return false;
    };
    // `~` may only appear as the escapes `~0` and `~1`
    (pointer.is_empty() || pointer.starts_with('/'))
        && pointer
            .split('~')
            .skip(1)
            .all(|rest| rest.starts_with(['0', '1']))
}

/// Extract `correlation_id(location = "...", description = "...", extensions(...))`
fn extract_correlation_id(nested: &syn::meta::ParseNestedMeta) -> syn::Result<CorrelationIdMeta> {
    let mut location = None;
    let mut description = None;
    let mut extensions = Vec::new();

    nested.parse_nested_meta(|inner| {
        if inner.path.is_ident("location") {
            let s: LitStr = inner.value()?.parse()?;
            if !is_runtime_expression(&s.value()) {
                return Err(syn::Error::new(
                    s.span(),
                    "`location` must be a runtime expression: `$message.header#/...` or \
                     `$message.payload#/...`, e.g. `\"$message.header#/correlationId\"`",
                ));
            }
            location = Some(s.value());
        } else if inner.path.is_ident("description") {
            let s: LitStr = inner.value()?.parse()?;
            description = Some(s.value());
        } else if inner.path.is_ident("extensions") {
            parse_extensions_into(&inner, &mut extensions)?;
        } else {
            return Err(inner.error(
                "unknown `correlation_id` field; expected `location`, `description` or `extensions`",
            ));
        }
        Ok(())
    })?;

    let Some(location) = location else {
        return Err(syn::Error::new_spanned(
            &nested.path,
            "`correlation_id(...)` requires `location = \"...\"`, \
             e.g. `location = \"$message.header#/correlationId\"`",
        ));
    };

    Ok(CorrelationIdMeta {
        location,
        description,
        extensions,
    })
}

/// Extract asyncapi metadata from `#[asyncapi(...)]` attributes.
///
/// Returns an error when an `#[asyncapi(...)]` attribute is malformed (e.g. a
/// value of the wrong literal type) so the derive macro can surface it as a
/// compile error rather than silently dropping the binding.
pub fn extract_asyncapi_meta(attrs: &[Attribute]) -> syn::Result<AsyncApiMeta> {
    let mut meta = AsyncApiMeta::default();

    for attr in attrs {
        if !attr.path().is_ident("asyncapi") {
            continue;
        }

        attr.parse_nested_meta(|nested| {
            if nested.path.is_ident("summary") {
                let value = nested.value()?;
                let s: syn::LitStr = value.parse()?;
                meta.summary = Some(s.value());
            } else if nested.path.is_ident("description") {
                let value = nested.value()?;
                let s: syn::LitStr = value.parse()?;
                meta.description = Some(s.value());
            } else if nested.path.is_ident("title") {
                let value = nested.value()?;
                let s: syn::LitStr = value.parse()?;
                meta.title = Some(s.value());
            } else if nested.path.is_ident("content_type") {
                let value = nested.value()?;
                let s: syn::LitStr = value.parse()?;
                meta.content_type = Some(s.value());
            } else if nested.path.is_ident("tags") {
                use syn::Token;
                use syn::punctuated::Punctuated;
                let _ = nested.value()?;
                let content;
                syn::bracketed!(content in nested.input);
                let names: Punctuated<syn::LitStr, Token![,]> =
                    content.parse_terminated(|stream| stream.parse(), Token![,])?;
                meta.tags = names.into_iter().map(|lit| lit.value()).collect();
            } else if nested.path.is_ident("headers") {
                meta.headers = Some(nested.value()?.parse()?);
            } else if nested.path.is_ident("correlation_id") {
                meta.correlation_id = Some(extract_correlation_id(&nested)?);
            } else if nested.path.is_ident("extensions") {
                parse_extensions_into(&nested, &mut meta.extensions)?;
            } else if nested.path.is_ident("triggers_binary") {
                // Flag attribute (no value)
                meta.triggers_binary = true;
            } else if nested.path.is_ident("message_name") {
                let value = nested.value()?;
                let s: syn::LitStr = value.parse()?;
                meta.message_name = Some(s.value());
            } else if nested.path.is_ident("mqtt") {
                let mut binding = MqttMessageBindingsMeta::default();

                nested.parse_nested_meta(|m| {
                    if m.path.is_ident("payload_format_indicator") {
                        let v = m.value()?;
                        let lit: syn::LitInt = v.parse()?;
                        binding.payload_format_indicator = Some(lit.base10_parse::<u8>()?);
                    } else if m.path.is_ident("correlation_data") {
                        let v = m.value()?;
                        let s: syn::Path = v.parse()?;
                        binding.correlation_data = Some(s);
                    } else if m.path.is_ident("content_type") {
                        let v = m.value()?;
                        let s: syn::LitStr = v.parse()?;
                        binding.content_type = Some(s.value());
                    } else if m.path.is_ident("response_topic") {
                        let v = m.value()?;
                        let expr: syn::Expr = v.parse()?;
                        binding.response_topic = parse_response_topic(expr);
                    } else if m.path.is_ident("binding_version") {
                        let v = m.value()?;
                        let s: syn::LitStr = v.parse()?;
                        binding.binding_version = Some(s.value());
                    }

                    Ok(())
                })?;

                meta.mqtt = Some(binding);
            }
            Ok(())
        })?;
    }

    Ok(meta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn test_extract_summary() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(summary = "Send a message")]
        }];

        let meta = extract_asyncapi_meta(&attrs).unwrap();
        assert_eq!(meta.summary, Some("Send a message".to_string()));
        assert_eq!(meta.description, None);
    }

    #[test]
    fn test_extract_multiple() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(summary = "Send message", description = "Sends a chat message to a room")]
        }];

        let meta = extract_asyncapi_meta(&attrs).unwrap();
        assert_eq!(meta.summary, Some("Send message".to_string()));
        assert_eq!(
            meta.description,
            Some("Sends a chat message to a room".to_string())
        );
    }

    #[test]
    fn test_extract_multiple_with_mqtt_bindings() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(mqtt(response_topic = "/a/b/d"))]
        }];

        let meta = extract_asyncapi_meta(&attrs).unwrap();
        assert_eq!(
            meta.mqtt,
            Some(MqttMessageBindingsMeta {
                response_topic: Some(ResponseTopicMeta::Uri("/a/b/d".to_string())),
                payload_format_indicator: None,
                content_type: None,
                correlation_data: None,
                binding_version: None
            })
        )
    }

    #[test]
    fn test_extract_content_type() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(content_type = "application/octet-stream")]
        }];

        let meta = extract_asyncapi_meta(&attrs).unwrap();
        assert_eq!(
            meta.content_type,
            Some("application/octet-stream".to_string())
        );
    }

    #[test]
    fn test_extract_none() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[derive(Debug)]
        }];

        let meta = extract_asyncapi_meta(&attrs).unwrap();
        assert_eq!(meta.summary, None);
        assert_eq!(meta.description, None);
    }

    #[test]
    fn test_extract_triggers_binary() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(triggers_binary)]
        }];

        let meta = extract_asyncapi_meta(&attrs).unwrap();
        assert!(meta.triggers_binary);
        assert_eq!(meta.content_type, None);
    }

    #[test]
    fn test_extract_title() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(title = "My Message")]
        }];

        let meta = extract_asyncapi_meta(&attrs).unwrap();
        assert_eq!(meta.title, Some("My Message".to_string()));
    }

    #[test]
    fn test_extract_message_name() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(message_name = "CurrentEditorResponse")]
        }];

        let meta = extract_asyncapi_meta(&attrs).unwrap();
        assert_eq!(meta.message_name, Some("CurrentEditorResponse".to_string()));
    }

    #[test]
    fn test_extract_headers_and_correlation_id() {
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(
                headers = common::Envelope<Trace>,
                correlation_id(
                    location = "$message.header#/correlationId",
                    description = "Matches a reply to its request",
                    extensions("x-generated" = true)
                ),
                summary = "after"
            )]
        }];

        let meta = extract_asyncapi_meta(&attrs).unwrap();
        let expected: Type = parse_quote!(common::Envelope<Trace>);
        assert_eq!(meta.headers, Some(expected));
        let correlation_id = meta.correlation_id.unwrap();
        assert_eq!(correlation_id.location, "$message.header#/correlationId");
        assert_eq!(
            correlation_id.description.as_deref(),
            Some("Matches a reply to its request")
        );
        assert_eq!(correlation_id.extensions.len(), 1);
        assert_eq!(meta.summary.as_deref(), Some("after"));
    }

    #[test]
    fn test_correlation_id_errors() {
        let error = |attr: Attribute| extract_asyncapi_meta(&[attr]).unwrap_err().to_string();

        assert!(
            error(parse_quote! { #[asyncapi(correlation_id(description = "no location"))] })
                .contains("requires `location")
        );
        assert!(
            error(parse_quote! { #[asyncapi(correlation_id(location = "correlationId"))] })
                .contains("must be a runtime expression")
        );
        assert!(
            error(parse_quote! {
                #[asyncapi(correlation_id(locaton = "$message.header#/id"))]
            })
            .contains("unknown `correlation_id` field")
        );
    }

    #[test]
    fn test_runtime_expressions() {
        for valid in [
            "$message.header#/correlationId",
            "$message.payload#/meta/id",
            "$message.header#/a~1b~0c",
            "$message.payload#",
        ] {
            assert!(is_runtime_expression(valid), "{valid}");
        }
        for invalid in [
            "",
            "$message.header",
            "$message.headers#/id",
            "$message.header#id",
            "$message.header/id",
            "$message.header#/a~2",
            "$message.header#/a~",
        ] {
            assert!(!is_runtime_expression(invalid), "{invalid}");
        }
    }

    #[test]
    fn test_malformed_mqtt_binding_errors() {
        // payload_format_indicator expects an integer literal; a string is invalid
        // and must surface as an error rather than being silently dropped.
        let attrs: Vec<Attribute> = vec![parse_quote! {
            #[asyncapi(mqtt(payload_format_indicator = "not-an-int"))]
        }];

        assert!(extract_asyncapi_meta(&attrs).is_err());
    }
}
