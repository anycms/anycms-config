use proc_macro::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{parse_macro_input, DeriveInput, LitStr, Token};

struct ConfigArgs {
    path: LitStr,
    env_prefix: Option<LitStr>,
    key: Option<LitStr>,
}

impl Parse for ConfigArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let path: LitStr = input.parse()?;
        let mut env_prefix = None;
        let mut key = None;

        while input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            let ident: syn::Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            if ident == "env_prefix" {
                env_prefix = Some(input.parse()?);
            } else if ident == "key" {
                key = Some(input.parse()?);
            } else {
                return Err(syn::Error::new(ident.span(), "expected `env_prefix` or `key`"));
            }
        }

        Ok(ConfigArgs { path, env_prefix, key })
    }
}

#[proc_macro_attribute]
pub fn config(args: TokenStream, input: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as ConfigArgs);
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = input.ident.clone();
    let config_path = args.path;

    let env_prefix_value = match args.env_prefix {
        Some(p) => p,
        None => LitStr::new("", proc_macro2::Span::call_site()),
    };

    let key_value = match args.key {
        Some(k) => quote! { Some(#k) },
        None => quote! { None },
    };

    let expanded = quote! {
        #input

        impl ::anycms_config::Config for #struct_name {
            const PATH: &'static str = #config_path;
            const COMPILED_DEFAULT: &'static str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", #config_path));
            const ENV_PREFIX: &'static str = #env_prefix_value;
            const KEY: Option<&'static str> = #key_value;
        }
        ::anycms_config::cached_config!(#struct_name);
    };

    expanded.into()
}
