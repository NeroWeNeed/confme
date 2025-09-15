use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use syn::Path;

pub struct Resolver(TokenStream);

impl Resolver {
    pub fn new<'a>(
        span: Span,
        items: impl IntoIterator<Item = &'a Path>,
    ) -> Result<Self, syn::Error> {
        let mut iter = items.into_iter();

        if let Some(first) = iter.next() {
            let mut output = quote! { #first() };
            while let Some(next) = iter.next() {
                
                output = quote! { or(#output,#next) };
            }
            Ok(Self(output))
        } else {
            Err(syn::Error::new(span, "no resolvers provided"))
        }
    }
}
impl ToTokens for Resolver {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.0.to_tokens(tokens);
    }
}
