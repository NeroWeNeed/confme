use quote::ToTokens;
use syn::{DataStruct, DeriveInput, parse_macro_input, spanned::Spanned};

use crate::config::Container;
pub(crate) mod config;

#[proc_macro_derive(Config, attributes(config))]
pub fn config_root(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let item = parse_macro_input!(item as DeriveInput);
    let span = item.span();
    let DeriveInput {
        attrs,
        vis: _,
        ident,
        generics,
        data,
    } = item;
    match data {
        syn::Data::Struct(DataStruct {
            struct_token: _,
            fields,
            semi_token: _,
        }) => match Container::new(ident, generics, fields, attrs)
            .map_err(|err| err.to_compile_error())
        {
            Ok(value) => value.to_token_stream(),
            Err(err) => err,
        }
        .into(),
        syn::Data::Enum(_) => syn::Error::new(span, "enums are not supported.")
            .to_compile_error()
            .into(),
        syn::Data::Union(_) => syn::Error::new(span, "unions are not supported.")
            .to_compile_error()
            .into(),
    }
}
