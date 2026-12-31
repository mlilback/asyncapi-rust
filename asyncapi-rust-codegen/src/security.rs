//! Security schemes: `#[asyncapi_security_scheme(...)]` parsing, validation
//! and code generation

use crate::extensions::{ExtensionMeta, extensions_tokens, parse_extensions_into};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::spanned::Spanned;
use syn::{Attribute, LitStr, Token};

/// The `type` values the AsyncAPI 3.0 Security Scheme Object allows, paired
/// with the matching `SecuritySchemeType` variant.
const SCHEME_TYPES: &[(&str, &str)] = &[
    ("userPassword", "UserPassword"),
    ("apiKey", "ApiKey"),
    ("X509", "X509"),
    ("symmetricEncryption", "SymmetricEncryption"),
    ("asymmetricEncryption", "AsymmetricEncryption"),
    ("httpApiKey", "HttpApiKey"),
    ("http", "Http"),
    ("oauth2", "Oauth2"),
    ("openIdConnect", "OpenIdConnect"),
    ("plain", "Plain"),
    ("scramSha256", "ScramSha256"),
    ("scramSha512", "ScramSha512"),
    ("gssapi", "Gssapi"),
];

/// A scheme declared with `#[asyncapi_security_scheme(...)]`
#[derive(Debug, Clone)]
pub struct SecuritySchemeMeta {
    pub name: String,
    /// Spec spelling of the type, e.g. `"httpApiKey"`; validated
    pub scheme_type: String,
    pub description: Option<String>,
    /// The spec's `name` field: header, query or cookie parameter name
    pub param_name: Option<String>,
    /// The spec's `in` field
    pub location: Option<String>,
    pub scheme: Option<String>,
    pub bearer_format: Option<String>,
    pub flows: Option<OAuthFlowsMeta>,
    pub open_id_connect_url: Option<String>,
    pub scopes: Option<Vec<String>>,
    pub extensions: Vec<ExtensionMeta>,
}

/// `flows(...)` inside a security scheme
#[derive(Debug, Clone, Default)]
pub struct OAuthFlowsMeta {
    pub implicit: Option<OAuthFlowMeta>,
    pub password: Option<OAuthFlowMeta>,
    pub client_credentials: Option<OAuthFlowMeta>,
    pub authorization_code: Option<OAuthFlowMeta>,
    pub extensions: Vec<ExtensionMeta>,
}

/// One flow inside `flows(...)`
#[derive(Debug, Clone, Default)]
pub struct OAuthFlowMeta {
    pub authorization_url: Option<String>,
    pub token_url: Option<String>,
    pub refresh_url: Option<String>,
    pub available_scopes: Vec<(String, String)>,
    pub extensions: Vec<ExtensionMeta>,
}

fn string_value(nested: &syn::meta::ParseNestedMeta) -> syn::Result<String> {
    let lit: LitStr = nested.value()?.parse()?;
    Ok(lit.value())
}

fn unknown_key(nested: &syn::meta::ParseNestedMeta, within: &str, expected: &str) -> syn::Error {
    let key = nested
        .path
        .get_ident()
        .map(|ident| ident.to_string())
        .unwrap_or_else(|| "?".to_string());
    nested.error(format!(
        "unknown key `{key}` in {within}; expected one of: {expected}"
    ))
}

/// Parse `available_scopes("scope" = "description", ...)`
fn parse_available_scopes(
    nested: &syn::meta::ParseNestedMeta,
    out: &mut Vec<(String, String)>,
) -> syn::Result<()> {
    let content;
    syn::parenthesized!(content in nested.input);
    while !content.is_empty() {
        let scope: LitStr = content.parse()?;
        content.parse::<Token![=]>()?;
        let description: LitStr = content.parse()?;
        if out.iter().any(|(name, _)| *name == scope.value()) {
            return Err(syn::Error::new(
                scope.span(),
                format!("duplicate scope \"{}\"", scope.value()),
            ));
        }
        out.push((scope.value(), description.value()));
        if !content.is_empty() {
            content.parse::<Token![,]>()?;
        }
    }
    Ok(())
}

/// Parse one flow, e.g. `client_credentials(token_url = "...", ...)`, and
/// check the URLs its kind requires.
fn parse_flow(nested: &syn::meta::ParseNestedMeta, kind: &str) -> syn::Result<OAuthFlowMeta> {
    let mut flow = OAuthFlowMeta::default();
    nested.parse_nested_meta(|inner| {
        if inner.path.is_ident("authorization_url") {
            flow.authorization_url = Some(string_value(&inner)?);
        } else if inner.path.is_ident("token_url") {
            flow.token_url = Some(string_value(&inner)?);
        } else if inner.path.is_ident("refresh_url") {
            flow.refresh_url = Some(string_value(&inner)?);
        } else if inner.path.is_ident("available_scopes") {
            parse_available_scopes(&inner, &mut flow.available_scopes)?;
        } else if inner.path.is_ident("extensions") {
            parse_extensions_into(&inner, &mut flow.extensions)?;
        } else {
            return Err(unknown_key(
                &inner,
                &format!("`{kind}(...)`"),
                "authorization_url, token_url, refresh_url, available_scopes, extensions",
            ));
        }
        Ok(())
    })?;

    let needs_authorization_url = matches!(kind, "implicit" | "authorization_code");
    let needs_token_url = matches!(
        kind,
        "password" | "client_credentials" | "authorization_code"
    );
    if needs_authorization_url && flow.authorization_url.is_none() {
        return Err(nested.error(format!(
            "the `{kind}` flow requires `authorization_url = \"...\"`"
        )));
    }
    if needs_token_url && flow.token_url.is_none() {
        return Err(nested.error(format!("the `{kind}` flow requires `token_url = \"...\"`")));
    }
    if !needs_authorization_url && flow.authorization_url.is_some() {
        return Err(nested.error(format!(
            "`authorization_url` does not apply to the `{kind}` flow"
        )));
    }
    if !needs_token_url && flow.token_url.is_some() {
        return Err(nested.error(format!("`token_url` does not apply to the `{kind}` flow")));
    }
    Ok(flow)
}

fn parse_flows(nested: &syn::meta::ParseNestedMeta) -> syn::Result<OAuthFlowsMeta> {
    let mut flows = OAuthFlowsMeta::default();
    nested.parse_nested_meta(|inner| {
        let slot = if inner.path.is_ident("implicit") {
            Some((&mut flows.implicit, "implicit"))
        } else if inner.path.is_ident("password") {
            Some((&mut flows.password, "password"))
        } else if inner.path.is_ident("client_credentials") {
            Some((&mut flows.client_credentials, "client_credentials"))
        } else if inner.path.is_ident("authorization_code") {
            Some((&mut flows.authorization_code, "authorization_code"))
        } else {
            None
        };

        if let Some((slot, kind)) = slot {
            if slot.is_some() {
                return Err(inner.error(format!("the `{kind}` flow is declared twice")));
            }
            *slot = Some(parse_flow(&inner, kind)?);
        } else if inner.path.is_ident("extensions") {
            parse_extensions_into(&inner, &mut flows.extensions)?;
        } else {
            return Err(unknown_key(
                &inner,
                "`flows(...)`",
                "implicit, password, client_credentials, authorization_code, extensions",
            ));
        }
        Ok(())
    })?;

    if flows.implicit.is_none()
        && flows.password.is_none()
        && flows.client_credentials.is_none()
        && flows.authorization_code.is_none()
    {
        return Err(nested.error(
            "`flows(...)` needs at least one of implicit, password, \
             client_credentials or authorization_code",
        ));
    }
    Ok(flows)
}

/// Extract a scheme from `#[asyncapi_security_scheme(...)]`, checking that
/// the fields present are the ones its `type` requires and allows.
pub fn extract_security_scheme(attr: &Attribute) -> syn::Result<SecuritySchemeMeta> {
    let mut name = None;
    let mut scheme_type: Option<LitStr> = None;
    let mut description = None;
    let mut param_name = None;
    let mut location: Option<LitStr> = None;
    let mut scheme = None;
    let mut bearer_format = None;
    let mut flows = None;
    let mut open_id_connect_url = None;
    let mut scopes = None;
    let mut extensions = Vec::new();

    attr.parse_nested_meta(|nested| {
        if nested.path.is_ident("name") {
            name = Some(string_value(&nested)?);
        } else if nested.path.is_ident("type") {
            scheme_type = Some(nested.value()?.parse()?);
        } else if nested.path.is_ident("description") {
            description = Some(string_value(&nested)?);
        } else if nested.path.is_ident("param_name") {
            param_name = Some(string_value(&nested)?);
        } else if nested.path.is_ident("in") {
            location = Some(nested.value()?.parse()?);
        } else if nested.path.is_ident("scheme") {
            scheme = Some(string_value(&nested)?);
        } else if nested.path.is_ident("bearer_format") {
            bearer_format = Some(string_value(&nested)?);
        } else if nested.path.is_ident("flows") {
            flows = Some(parse_flows(&nested)?);
        } else if nested.path.is_ident("open_id_connect_url") {
            open_id_connect_url = Some(string_value(&nested)?);
        } else if nested.path.is_ident("scopes") {
            let _ = nested.value()?;
            let content;
            syn::bracketed!(content in nested.input);
            let names: syn::punctuated::Punctuated<LitStr, Token![,]> =
                content.parse_terminated(|stream| stream.parse(), Token![,])?;
            scopes = Some(names.into_iter().map(|lit| lit.value()).collect::<Vec<_>>());
        } else if nested.path.is_ident("extensions") {
            parse_extensions_into(&nested, &mut extensions)?;
        } else {
            return Err(unknown_key(
                &nested,
                "`#[asyncapi_security_scheme(...)]`",
                "name, type, description, param_name, in, scheme, bearer_format, flows, \
                 open_id_connect_url, scopes, extensions",
            ));
        }
        Ok(())
    })?;

    let Some(name) = name else {
        return Err(syn::Error::new_spanned(
            attr,
            "`#[asyncapi_security_scheme(...)]` requires `name = \"...\"`",
        ));
    };
    let Some(scheme_type) = scheme_type else {
        return Err(syn::Error::new_spanned(
            attr,
            format!("security scheme \"{name}\" requires `type = \"...\"`"),
        ));
    };
    let type_name = scheme_type.value();
    if !SCHEME_TYPES.iter().any(|(spec, _)| *spec == type_name) {
        let valid: Vec<_> = SCHEME_TYPES.iter().map(|(spec, _)| *spec).collect();
        return Err(syn::Error::new(
            scheme_type.span(),
            format!(
                "unknown security scheme type \"{type_name}\"; expected one of: {}",
                valid.join(", ")
            ),
        ));
    }

    // Which fields each type requires and accepts, from the Security Scheme
    // Object's "Applies To" column.
    let span = attr.span();
    let check = |present: bool, field: &str, applies: &[&str], required: bool| {
        let applies_here = applies.contains(&type_name.as_str());
        if present && !applies_here {
            Err(syn::Error::new(
                span,
                format!(
                    "`{field}` does not apply to security scheme type \"{type_name}\" \
                     (it applies to: {})",
                    applies.join(", ")
                ),
            ))
        } else if !present && applies_here && required {
            Err(syn::Error::new(
                span,
                format!("security scheme type \"{type_name}\" requires `{field}`"),
            ))
        } else {
            Ok(())
        }
    };
    check(param_name.is_some(), "param_name", &["httpApiKey"], true)?;
    check(location.is_some(), "in", &["apiKey", "httpApiKey"], true)?;
    check(scheme.is_some(), "scheme", &["http"], true)?;
    check(bearer_format.is_some(), "bearer_format", &["http"], false)?;
    check(flows.is_some(), "flows", &["oauth2"], true)?;
    check(
        open_id_connect_url.is_some(),
        "open_id_connect_url",
        &["openIdConnect"],
        true,
    )?;
    check(
        scopes.is_some(),
        "scopes",
        &["oauth2", "openIdConnect"],
        false,
    )?;

    let location = match location {
        None => None,
        Some(lit) => {
            let value = lit.value();
            let allowed: &[&str] = if type_name == "apiKey" {
                &["user", "password"]
            } else {
                &["query", "header", "cookie"]
            };
            if !allowed.contains(&value.as_str()) {
                return Err(syn::Error::new(
                    lit.span(),
                    format!(
                        "`in = \"{value}\"` is not valid for type \"{type_name}\"; \
                         expected one of: {}",
                        allowed.join(", ")
                    ),
                ));
            }
            Some(value)
        }
    };

    // An oauth2 scheme's needed scopes should be ones its flows offer.
    if let (Some(flows), Some(scopes)) = (&flows, &scopes) {
        let offered: Vec<&str> = [
            &flows.implicit,
            &flows.password,
            &flows.client_credentials,
            &flows.authorization_code,
        ]
        .into_iter()
        .flatten()
        .flat_map(|flow| flow.available_scopes.iter().map(|(name, _)| name.as_str()))
        .collect();
        if let Some(missing) = scopes
            .iter()
            .find(|scope| !offered.contains(&scope.as_str()))
        {
            return Err(syn::Error::new(
                span,
                format!(
                    "scope \"{missing}\" on security scheme \"{name}\" is not in any flow's \
                     `available_scopes`"
                ),
            ));
        }
    }

    Ok(SecuritySchemeMeta {
        name,
        scheme_type: type_name,
        description,
        param_name,
        location,
        scheme,
        bearer_format,
        flows,
        open_id_connect_url,
        scopes,
        extensions,
    })
}

fn optional_string(value: &Option<String>) -> TokenStream {
    match value {
        Some(s) => quote! { Some(#s.to_string()) },
        None => quote! { None },
    }
}

fn flow_tokens(flow: &Option<OAuthFlowMeta>) -> TokenStream {
    let Some(flow) = flow else {
        return quote! { None };
    };
    let authorization_url = optional_string(&flow.authorization_url);
    let token_url = optional_string(&flow.token_url);
    let refresh_url = optional_string(&flow.refresh_url);
    let scope_names = flow.available_scopes.iter().map(|(name, _)| name);
    let scope_descriptions = flow.available_scopes.iter().map(|(_, desc)| desc);
    let extensions = extensions_tokens(&flow.extensions);
    quote! {
        Some(asyncapi_rust::OAuthFlow {
            authorization_url: #authorization_url,
            token_url: #token_url,
            refresh_url: #refresh_url,
            available_scopes: {
                let mut scopes = asyncapi_rust::indexmap::IndexMap::new();
                #( scopes.insert(#scope_names.to_string(), #scope_descriptions.to_string()); )*
                scopes
            },
            extensions: #extensions,
        })
    }
}

/// Tokens building the `SecurityScheme` for a declared scheme
pub fn security_scheme_tokens(meta: &SecuritySchemeMeta) -> TokenStream {
    let variant = SCHEME_TYPES
        .iter()
        .find(|(spec, _)| *spec == meta.scheme_type)
        .map(|(_, variant)| syn::Ident::new(variant, Span::call_site()))
        .expect("scheme type validated during parsing");

    let location = match meta.location.as_deref() {
        None => quote! { None },
        Some(value) => {
            let variant = match value {
                "user" => "User",
                "password" => "Password",
                "query" => "Query",
                "header" => "Header",
                _ => "Cookie",
            };
            let variant = syn::Ident::new(variant, Span::call_site());
            quote! { Some(asyncapi_rust::SecuritySchemeLocation::#variant) }
        }
    };

    let flows = match &meta.flows {
        None => quote! { None },
        Some(flows) => {
            let implicit = flow_tokens(&flows.implicit);
            let password = flow_tokens(&flows.password);
            let client_credentials = flow_tokens(&flows.client_credentials);
            let authorization_code = flow_tokens(&flows.authorization_code);
            let extensions = extensions_tokens(&flows.extensions);
            quote! {
                Some(asyncapi_rust::OAuthFlows {
                    implicit: #implicit,
                    password: #password,
                    client_credentials: #client_credentials,
                    authorization_code: #authorization_code,
                    extensions: #extensions,
                })
            }
        }
    };

    let scopes = match &meta.scopes {
        None => quote! { None },
        Some(scopes) => quote! { Some(vec![#(#scopes.to_string()),*]) },
    };

    let description = optional_string(&meta.description);
    let param_name = optional_string(&meta.param_name);
    let scheme = optional_string(&meta.scheme);
    let bearer_format = optional_string(&meta.bearer_format);
    let open_id_connect_url = optional_string(&meta.open_id_connect_url);
    let extensions = extensions_tokens(&meta.extensions);

    quote! {
        asyncapi_rust::SecurityScheme {
            scheme_type: asyncapi_rust::SecuritySchemeType::#variant,
            description: #description,
            name: #param_name,
            location: #location,
            scheme: #scheme,
            bearer_format: #bearer_format,
            flows: #flows,
            open_id_connect_url: #open_id_connect_url,
            scopes: #scopes,
            extensions: #extensions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn err(attr: Attribute) -> String {
        extract_security_scheme(&attr).unwrap_err().to_string()
    }

    #[test]
    fn parses_http_api_key() {
        let meta = extract_security_scheme(&parse_quote! {
            #[asyncapi_security_scheme(name = "apiKey", type = "httpApiKey", param_name = "X-API-Key", in = "header")]
        })
        .unwrap();
        assert_eq!(meta.scheme_type, "httpApiKey");
        assert_eq!(meta.param_name.as_deref(), Some("X-API-Key"));
        assert_eq!(meta.location.as_deref(), Some("header"));
    }

    #[test]
    fn parses_oauth2_flows() {
        let meta = extract_security_scheme(&parse_quote! {
            #[asyncapi_security_scheme(
                name = "oauth",
                type = "oauth2",
                flows(
                    client_credentials(
                        token_url = "https://auth.example.com/token",
                        available_scopes("chat:read" = "Read", "chat:write" = "Write")
                    ),
                    authorization_code(
                        authorization_url = "https://auth.example.com/authorize",
                        token_url = "https://auth.example.com/token",
                        available_scopes("chat:read" = "Read")
                    )
                ),
                scopes = ["chat:write"]
            )]
        })
        .unwrap();
        let flows = meta.flows.unwrap();
        assert_eq!(flows.client_credentials.unwrap().available_scopes.len(), 2);
        assert!(flows.authorization_code.is_some());
        assert_eq!(meta.scopes.unwrap(), ["chat:write"]);
    }

    #[test]
    fn rejects_unknown_type_and_keys() {
        assert!(
            err(parse_quote! { #[asyncapi_security_scheme(name = "a", type = "basic")] })
                .contains("unknown security scheme type \"basic\"")
        );
        assert!(
            err(
                parse_quote! { #[asyncapi_security_scheme(name = "a", type = "plain", nme = "x")] }
            )
            .contains("unknown key `nme`")
        );
    }

    #[test]
    fn enforces_required_and_inapplicable_fields() {
        assert!(
            err(parse_quote! { #[asyncapi_security_scheme(name = "a", type = "httpApiKey", in = "header")] })
                .contains("requires `param_name`")
        );
        assert!(
            err(parse_quote! { #[asyncapi_security_scheme(name = "a", type = "http")] })
                .contains("requires `scheme`")
        );
        assert!(
            err(parse_quote! { #[asyncapi_security_scheme(name = "a", type = "plain", scheme = "bearer")] })
                .contains("`scheme` does not apply")
        );
        assert!(
            err(parse_quote! { #[asyncapi_security_scheme(name = "a", type = "apiKey", in = "header")] })
                .contains("`in = \"header\"` is not valid for type \"apiKey\"")
        );
        assert!(
            err(parse_quote! { #[asyncapi_security_scheme(name = "a", type = "openIdConnect")] })
                .contains("requires `open_id_connect_url`")
        );
    }

    #[test]
    fn enforces_flow_urls_and_scopes() {
        assert!(
            err(parse_quote! {
                #[asyncapi_security_scheme(name = "a", type = "oauth2", flows(implicit(token_url = "https://t")))]
            })
            .contains("the `implicit` flow requires `authorization_url")
        );
        assert!(
            err(parse_quote! {
                #[asyncapi_security_scheme(name = "a", type = "oauth2", flows(extensions("x-a" = 1)))]
            })
            .contains("needs at least one of")
        );
        assert!(
            err(parse_quote! {
                #[asyncapi_security_scheme(
                    name = "a",
                    type = "oauth2",
                    flows(password(token_url = "https://t", available_scopes("read" = "Read"))),
                    scopes = ["write"]
                )]
            })
            .contains("scope \"write\"")
        );
    }
}
