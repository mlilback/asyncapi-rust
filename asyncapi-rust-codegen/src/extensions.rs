//! Parsing and code generation for specification extensions (`x-` fields)

use proc_macro2::{TokenStream, TokenTree};
use quote::quote;
use syn::{LitStr, Token};

/// One `"x-key" = <value>` entry from an `extensions(...)` list.
///
/// The value is kept as raw tokens and handed to `serde_json::json!`, so it may
/// be any JSON literal (`"text"`, `3`, `true`, `null`), a JSON object or array
/// written inline, or a Rust expression such as a constant.
#[derive(Debug, Clone)]
pub struct ExtensionMeta {
    pub key: String,
    pub value: TokenStream,
}

/// Parse `extensions("x-a" = 1, "x-b" = { "k": "v" })` from nested meta,
/// appending to `out`. Called with `nested.path` already matched as
/// `extensions`.
///
/// Keys must start with `x-`, as the spec requires, and must be unique across
/// every `extensions(...)` list on the same attribute target.
pub fn parse_extensions_into(
    nested: &syn::meta::ParseNestedMeta,
    out: &mut Vec<ExtensionMeta>,
) -> syn::Result<()> {
    let content;
    syn::parenthesized!(content in nested.input);

    while !content.is_empty() {
        let key: LitStr = content.parse()?;
        let key_value = key.value();

        if !key_value.starts_with("x-") || key_value.len() == 2 {
            return Err(syn::Error::new(
                key.span(),
                format!(
                    "specification extension keys must start with `x-` and name something, \
                     e.g. `\"x-internal\"`; got `\"{key_value}\"`"
                ),
            ));
        }
        if out.iter().any(|ext| ext.key == key_value) {
            return Err(syn::Error::new(
                key.span(),
                format!("duplicate specification extension `\"{key_value}\"`"),
            ));
        }

        content.parse::<Token![=]>()?;

        // A value runs to the next top-level comma. Objects and arrays are a
        // single token tree, so commas inside them don't end the value.
        let mut value = TokenStream::new();
        while !content.is_empty() && !content.peek(Token![,]) {
            let tt: TokenTree = content.parse()?;
            value.extend([tt]);
        }
        if value.is_empty() {
            return Err(syn::Error::new(
                key.span(),
                format!("specification extension `\"{key_value}\"` needs a value"),
            ));
        }

        out.push(ExtensionMeta {
            key: key_value,
            value,
        });

        if !content.is_empty() {
            content.parse::<Token![,]>()?;
        }
    }

    Ok(())
}

/// Tokens building the `extensions` field value for a generated model object.
pub fn extensions_tokens(extensions: &[ExtensionMeta]) -> TokenStream {
    if extensions.is_empty() {
        return quote! { asyncapi_rust::indexmap::IndexMap::new() };
    }

    let inserts = extensions.iter().map(|ExtensionMeta { key, value }| {
        quote! {
            extensions.insert(#key.to_string(), asyncapi_rust::serde_json::json!(#value));
        }
    });

    quote! {
        {
            let mut extensions = asyncapi_rust::indexmap::IndexMap::new();
            #(#inserts)*
            extensions
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::{Attribute, parse_quote};

    fn parse(attr: Attribute) -> syn::Result<Vec<ExtensionMeta>> {
        let mut out = Vec::new();
        attr.parse_nested_meta(|nested| {
            if nested.path.is_ident("extensions") {
                parse_extensions_into(&nested, &mut out)?;
            }
            Ok(())
        })?;
        Ok(out)
    }

    #[test]
    fn parses_literals_objects_and_arrays() {
        let exts = parse(parse_quote! {
            #[asyncapi(extensions(
                "x-owner" = "chat-team",
                "x-limits" = { "rate": 10, "burst": [1, 2] },
                "x-retries" = -1,
                "x-flag" = true,
            ))]
        })
        .unwrap();

        let keys: Vec<_> = exts.iter().map(|e| e.key.as_str()).collect();
        assert_eq!(keys, ["x-owner", "x-limits", "x-retries", "x-flag"]);
        assert_eq!(exts[2].value.to_string(), "- 1");
    }

    #[test]
    fn rejects_keys_without_x_prefix() {
        let err = parse(parse_quote! { #[asyncapi(extensions("owner" = "me"))] }).unwrap_err();
        assert!(err.to_string().contains("must start with `x-`"));

        let err = parse(parse_quote! { #[asyncapi(extensions("x-" = 1))] }).unwrap_err();
        assert!(err.to_string().contains("must start with `x-`"));
    }

    #[test]
    fn rejects_duplicates_across_lists() {
        let err = parse(parse_quote! {
            #[asyncapi(extensions("x-a" = 1), extensions("x-a" = 2))]
        })
        .unwrap_err();
        assert!(err.to_string().contains("duplicate"));
    }

    #[test]
    fn rejects_missing_value() {
        let err = parse(parse_quote! { #[asyncapi(extensions("x-a" = ))] }).unwrap_err();
        assert!(err.to_string().contains("needs a value"));
    }
}
