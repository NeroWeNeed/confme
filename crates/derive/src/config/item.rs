use quote::ToTokens;
use syn::{
    Attribute, Field, Ident, LitStr, Path, Token, parenthesized, punctuated::Punctuated,
    spanned::Spanned,
};

const CONFIG_ATTR: &'static str = "config";
const CONFIG_ATTR_NAME: &'static str = "name";
const CONFIG_ATTR_RESOLVER: &'static str = "resolver";
const CONFIG_ATTR_METADATA: &'static str = "metadata";
pub struct ConfigItemAttrs {
    pub(crate) name: Option<LitStr>,
    pub(crate) resolvers: Option<Punctuated<Path, Token![,]>>,
    pub(crate) metadata: Option<Path>,
}
impl TryFrom<Vec<Attribute>> for ConfigItemAttrs {
    type Error = syn::Error;

    fn try_from(value: Vec<Attribute>) -> Result<Self, Self::Error> {
        let mut resolvers: Option<Punctuated<Path, Token![,]>> = None;
        let mut name: Option<LitStr> = None;
        let mut metadata: Option<Path> = None;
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
                        if meta.path.is_ident(CONFIG_ATTR_NAME) {
                            name = Some(meta.value()?.parse()?);
                            return Ok(());
                        }
                        if meta.path.is_ident(CONFIG_ATTR_RESOLVER) {
                            let content;
                            parenthesized!(content in meta.input);
                            let value: Path = content.parse()?;
                            let next = resolvers.get_or_insert_default();
                            next.push(value);
                            return Ok(());
                        }
                        if meta.path.is_ident(CONFIG_ATTR_METADATA) {
                            metadata = Some(meta.value()?.parse()?);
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
        Ok(Self {
            name,
            resolvers,
            metadata,
        })
    }
}

pub struct Item {
    pub field: Field,
    pub name: ConfigItemName,
    pub resolvers: Punctuated<Path, Token![,]>,
    pub metadata: Option<Path>,
}

impl Item {
    pub fn resolvers(&self) -> &Punctuated<Path, Token![,]> {
        &self.resolvers
    }
}

pub enum ConfigItemName {
    Ident(Ident),
    Lit(LitStr),
}
impl ToTokens for ConfigItemName {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        match self {
            ConfigItemName::Ident(value) => {
                value.to_string().to_tokens(tokens);
            }
            ConfigItemName::Lit(value) => {
                value.to_tokens(tokens);
            }
        }
    }
}

impl TryFrom<Field> for Item {
    type Error = syn::Error;

    fn try_from(value: Field) -> Result<Self, Self::Error> {
        let ConfigItemAttrs {
            name,
            resolvers,
            metadata,
        } = value.attrs.clone().try_into()?;
        let name = if let Some(name) = name {
            ConfigItemName::Lit(name)
        } else if let Some(ref name) = value.ident {
            ConfigItemName::Ident(name.clone())
        } else {
            return Err(syn::Error::new(value.span(), "unable to determine name"));
        };
        Ok(Item {
            field: value,
            name,
            resolvers: resolvers.unwrap_or_default(),
            metadata,
        })
    }
}
