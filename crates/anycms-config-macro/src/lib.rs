use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, LitStr};

#[proc_macro_attribute]
pub fn config(args: TokenStream, input: TokenStream) -> TokenStream {
    let config_path = parse_macro_input!(args as LitStr);

    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = input.ident.clone();

    let expanded = quote! {
        #input

        impl ::anycms_config::Config for #struct_name {
            const PATH: &'static str = #config_path;
            const COMPILED_DEFAULT: &'static str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", #config_path));
        }
        ::anycms_config::cached_config!(#struct_name);
    };

    expanded.into()
}
