use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Error, FnArg, Ident, ItemFn, LitStr, Pat, Result, Token, parse_macro_input};

#[derive(Clone, Copy)]
enum Mode {
    All,
    Any,
}

struct AttributeArgs {
    permissions: Vec<LitStr>,
    mode: Mode,
}

impl Parse for AttributeArgs {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut permissions = Vec::new();
        let mut mode = Mode::All;
        let mut mode_was_set = false;

        while !input.is_empty() {
            if input.peek(Ident) {
                let identifier = input.parse::<Ident>()?;
                if identifier != "mode" {
                    return Err(Error::new(
                        identifier.span(),
                        "expected a permission string or `mode = \"all\"` / `mode = \"any\"`",
                    ));
                }
                if mode_was_set {
                    return Err(Error::new(
                        identifier.span(),
                        "permission mode was specified more than once",
                    ));
                }

                input.parse::<Token![=]>()?;
                let value = input.parse::<LitStr>()?;
                mode = match value.value().as_str() {
                    "all" => Mode::All,
                    "any" => Mode::Any,
                    _ => {
                        return Err(Error::new(
                            value.span(),
                            "permission mode must be `\"all\"` or `\"any\"`",
                        ));
                    }
                };
                mode_was_set = true;
            } else {
                let permission = input.parse::<LitStr>()?;
                if permission.value().trim().is_empty() {
                    return Err(Error::new(
                        permission.span(),
                        "permission name must not be empty or whitespace-only",
                    ));
                }
                permissions.push(permission);
            }

            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        }

        if permissions.is_empty() {
            return Err(Error::new(
                Span::call_site(),
                "at least one permission string is required",
            ));
        }

        Ok(Self { permissions, mode })
    }
}

/// Protects an asynchronous Actix Web handler with application-defined permissions.
///
/// Permissions use AND semantics by default. Add `mode = "any"` to require at least one
/// permission instead, for example `#[permissions("tenant.read", "tenant.list", mode = "any")]`.
#[proc_macro_attribute]
pub fn permissions(arguments: TokenStream, input: TokenStream) -> TokenStream {
    let arguments = parse_macro_input!(arguments as AttributeArgs);
    let function = parse_macro_input!(input as ItemFn);

    match expand(arguments, function) {
        Ok(output) => output.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

fn expand(arguments: AttributeArgs, function: ItemFn) -> Result<TokenStream2> {
    if function.sig.asyncness.is_none() {
        return Err(Error::new_spanned(
            function.sig.fn_token,
            "`#[permissions]` can only be applied to an async function",
        ));
    }
    if function.sig.constness.is_some()
        || function.sig.unsafety.is_some()
        || function.sig.abi.is_some()
        || function.sig.variadic.is_some()
    {
        return Err(Error::new_spanned(
            &function.sig,
            "`#[permissions]` requires a safe, non-extern async handler",
        ));
    }
    if matches!(function.sig.output, syn::ReturnType::Default) {
        return Err(Error::new_spanned(
            &function.sig,
            "protected handlers must return a type implementing `actix_web::Responder`",
        ));
    }

    let mut handler_arguments = Vec::new();
    for argument in &function.sig.inputs {
        let FnArg::Typed(argument) = argument else {
            return Err(Error::new_spanned(
                argument,
                "`#[permissions]` does not support receiver arguments",
            ));
        };
        let Pat::Ident(pattern) = &*argument.pat else {
            return Err(Error::new_spanned(
                &argument.pat,
                "handler parameters must use simple identifier patterns",
            ));
        };
        if pattern.by_ref.is_some() || pattern.subpat.is_some() {
            return Err(Error::new_spanned(
                &argument.pat,
                "handler parameters must use simple identifier patterns",
            ));
        }
        handler_arguments.push(pattern.ident.clone());
    }

    let runtime = crate_path("actix-permissions", "actix_permissions");
    let actix_web = crate_path("actix-web", "actix_web");
    let function_name = &function.sig.ident;
    let helper_name = format_ident!(
        "__actix_permissions_inner_{}",
        function_name,
        span = Span::mixed_site()
    );
    let request_name = unique_request_name(&handler_arguments);

    let mut helper = function.clone();
    helper.sig.ident = helper_name.clone();
    helper.vis = syn::Visibility::Inherited;
    helper.attrs.clear();

    let mut wrapper_signature = function.sig.clone();
    wrapper_signature
        .inputs
        .push(syn::parse_quote!(#request_name: #actix_web::HttpRequest));
    wrapper_signature.output = syn::parse_quote!(-> #actix_web::HttpResponse);

    let visibility = &function.vis;
    let attributes = &function.attrs;
    let permission_names = &arguments.permissions;
    let mode = match arguments.mode {
        Mode::All => quote!(#runtime::PermissionMode::All),
        Mode::Any => quote!(#runtime::PermissionMode::Any),
    };

    Ok(quote! {
        #helper

        #(#attributes)*
        #visibility #wrapper_signature {
            let __actix_permissions_values = [
                #(#runtime::Permission::new(#permission_names)),*
            ];
            let __actix_permissions_required = match __actix_permissions_values
                .into_iter()
                .collect::<::core::result::Result<::std::vec::Vec<_>, _>>()
            {
                Ok(permissions) => permissions,
                Err(_) => return #actix_web::HttpResponse::InternalServerError().finish(),
            };

            if let Err(response) = #runtime::authorize_request(
                &#request_name,
                &__actix_permissions_required,
                #mode,
            )
            .await
            {
                return *response;
            }

            let response = #helper_name(#(#handler_arguments),*).await;
            #actix_web::Responder::respond_to(response, &#request_name)
        }
    })
}

fn unique_request_name(handler_arguments: &[Ident]) -> Ident {
    let mut suffix = 0;
    loop {
        let name = if suffix == 0 {
            "__actix_permissions_request".to_owned()
        } else {
            format!("__actix_permissions_request_{suffix}")
        };
        if !handler_arguments.iter().any(|argument| argument == &name) {
            return Ident::new(&name, Span::mixed_site());
        }
        suffix += 1;
    }
}

fn crate_path(package: &str, fallback: &str) -> TokenStream2 {
    match crate_name(package) {
        Ok(FoundCrate::Itself) => {
            let identifier = Ident::new(fallback, Span::call_site());
            quote!(::#identifier)
        }
        Ok(FoundCrate::Name(name)) => {
            let identifier = Ident::new(&name.replace('-', "_"), Span::call_site());
            quote!(::#identifier)
        }
        Err(_) => {
            let identifier = Ident::new(fallback, Span::call_site());
            quote!(::#identifier)
        }
    }
}
