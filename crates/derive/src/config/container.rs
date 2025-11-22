use proc_macro2::Span;
use quote::{ToTokens, quote, quote_spanned};
use syn::{
    Attribute, Fields, Generics, Ident, Path, Token, parenthesized, punctuated::Punctuated,
    spanned::Spanned,
};

use crate::config::{Context, Item, Resolver};

const CONFIG_ATTR: &'static str = "config";
const CONFIG_ATTR_CONTEXT: &'static str = "context";
const CONFIG_ATTR_RESOLVER: &'static str = "resolver";
pub struct ContainerAttrs {
    resolvers: Punctuated<Path, Token![,]>,
    context: Punctuated<Context, Token![,]>,
}
impl TryFrom<Vec<Attribute>> for ContainerAttrs {
    type Error = syn::Error;

    fn try_from(value: Vec<Attribute>) -> Result<Self, Self::Error> {
        let mut resolvers: Punctuated<Path, Token![,]> = Punctuated::default();
        let mut context: Punctuated<Context, Token![,]> = Punctuated::default();
        for Attribute {
            pound_token: _,
            style: _,
            bracket_token: _,
            meta,
        } in value
            .iter()
            .filter(|attr| attr.path().is_ident(CONFIG_ATTR))
        {
            match meta {
                syn::Meta::Path(meta) => {
                    return Err(syn::Error::new(
                        meta.span(),
                        "must be comma-separated list of resolvers",
                    ));
                }
                syn::Meta::List(meta) => {
                    meta.parse_nested_meta(|meta| {
                        if meta.path.is_ident(CONFIG_ATTR_CONTEXT) {
                            let content;
                            parenthesized!(content in meta.input);
                            context.extend(Punctuated::<Context, Token![,]>::parse_terminated(
                                &content,
                            )?);
                            return Ok(());
                        }
                        if meta.path.is_ident(CONFIG_ATTR_RESOLVER) {
                            let content;
                            parenthesized!(content in meta.input);
                            resolvers
                                .extend(Punctuated::<Path, Token![,]>::parse_terminated(&content)?);
                            return Ok(());
                        }

                        Err(syn::Error::new(meta.input.span(), "unrecognized attribute"))
                    })?;
                }
                syn::Meta::NameValue(meta) => {
                    return Err(syn::Error::new(
                        meta.span(),
                        "must be comma-separated list of resolvers",
                    ));
                }
            }
        }
        Ok(ContainerAttrs { resolvers, context })
    }
}

pub struct Container {
    braced: bool,
    items: Vec<(Item, Resolver)>,
    ident: Ident,
    generics: Generics,
    context: Punctuated<Context, Token![,]>,
}

impl Container {
    pub fn new(
        ident: Ident,
        generics: Generics,
        fields: Fields,
        attrs: Vec<Attribute>,
    ) -> Result<Self, syn::Error> {
        let ContainerAttrs { resolvers, context } = attrs.try_into()?;
        let mut items: Vec<(Item, Resolver)> = Vec::new();
        let braced;
        match fields {
            Fields::Named(fields) => {
                braced = true;
                for field in fields.named {
                    let span = field.span();
                    let item: Item = field.try_into()?;
                    let resolver =
                        Resolver::new(span, resolvers.iter().chain(item.resolvers().iter()))?;
                    items.push((item, resolver));
                }
            }
            Fields::Unnamed(fields) => {
                braced = false;
                for field in fields.unnamed {
                    let span = field.span();
                    let item: Item = field.try_into()?;
                    let resolver =
                        Resolver::new(span, resolvers.iter().chain(item.resolvers().iter()))?;
                    items.push((item, resolver));
                }
            }
            Fields::Unit => {
                braced = false;
            }
        }
        Ok(Self {
            braced,
            items,
            ident,
            generics,
            context,
        })
    }
}
const PARAM_CONTEXT: &'static str = "context";
impl ToTokens for Container {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        let Container {
            braced,
            items,
            ident,
            generics,
            context,
        } = self;
        let param_context = Ident::new(PARAM_CONTEXT, Span::call_site());
        let init = items
            .into_iter()
            .map(
                |(
                    Item {
                        field,
                        name,
                        resolvers: _,
                        metadata,
                    },
                    resolver,
                )| {
                    let ident = &field.ident;
                    let span = field.span();
                    let metadata = metadata.as_ref().map_or_else(
                        || quote_spanned! { span => () },
                        |metadata| metadata.to_token_stream(),
                    );
                    quote! {
                        #ident: #resolver.resolve(&#name,&#param_context,&#metadata)?
                    }
                    .to_token_stream()
                },
            )
            .collect::<Vec<_>>();
        let init = if *braced {
            quote! {Self { #(#init),* } }
        } else {
            quote! {Self(#(#init),*) }
        };
        let (impls, types, wheres) = generics.split_for_impl();
        for Context {
            paren: _,
            context,
            comma: _,
            error,
        } in context
        {
            quote! {
                impl #impls confme_commons::ConfigRoot<#context,#error> for #ident #types #wheres {
                    fn resolve(context: Context) -> Result<Self, Error> {
                        Ok(#init)
                    }
                }
            }
            .to_tokens(tokens);
        }
    }
}
