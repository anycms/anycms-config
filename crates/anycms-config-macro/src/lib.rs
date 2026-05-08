use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, LitStr};

#[proc_macro_attribute]
pub fn config(args: TokenStream, input: TokenStream) -> TokenStream {
    let config_path = parse_macro_input!(args as LitStr).value();

    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = input.ident.clone();

    let expanded = quote! {
        #input

        impl ::anycms_config::Config for #struct_name {
            const PATH: &'static str = #config_path;

            fn load() -> Self {
                match std::fs::read_to_string(Self::PATH) {
                    Ok(content) => toml::from_str(&content).unwrap_or_else(|err| {
                        panic!("Failed to parse config file at {}: {}", Self::PATH, err);
                    }),
                    Err(_) => Self::default(),
                }
            }
        }
        ::anycms_config::cached_config!(#struct_name);
    };

    expanded.into()
}
