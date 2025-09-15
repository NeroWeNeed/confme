use syn::{
    Path, parenthesized,
    parse::{Parse, ParseStream},
};

pub struct Context {
    #[allow(unused)]
    pub paren: syn::token::Paren,
    pub context: Path,
    #[allow(unused)]
    pub comma: syn::token::Comma,
    pub error: Path,
}

impl Parse for Context {
    fn parse(input: ParseStream) -> Result<Self, syn::Error> {
        let content;
        Ok(Self {
            paren: parenthesized!(content in input),
            context: content.parse()?,
            comma: content.parse()?,
            error: content.parse()?,
        })
    }
}
