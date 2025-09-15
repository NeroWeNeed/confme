use std::marker::PhantomData;

use crate::{accessor::ValueResolver, name::FnNameUntil, resolver::ConfigResolver};

pub trait TomlContext {
    fn root(&self) -> &toml::Value;
}

pub struct Toml<Handler, Error, Context, Metadata>(
    Handler,
    PhantomData<Context>,
    PhantomData<Metadata>,
    PhantomData<Error>,
);

impl<Context, Metadata, Handler, Error, Value> ConfigResolver<Value>
    for Toml<Handler, Error, Context, Metadata>
where
    Context: TomlContext,
    Handler: ValueResolver<toml::Value, Value, Context = Context, Metadata = Metadata>,
    Error: From<Handler::Error> + From<toml::de::Error> + From<std::fmt::Error>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = Error;

    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: crate::name::Name,
    {
        let root = context.root();

        if let Some(value) = TomlValueResolver.on(Some(&root), name)? {
            Ok(self.0.resolve(context, metadata, value.clone())?)
        } else {
            Ok(None)
        }
    }
}
struct TomlValueResolver;
impl<'b> FnNameUntil<Option<&'b toml::Value>, std::fmt::Error> for TomlValueResolver {
    fn on<'a, N>(
        &self,
        data: Option<&'b toml::Value>,
        name: &N,
    ) -> Result<Option<&'b toml::Value>, std::fmt::Error>
    where
        N: crate::name::Name,
    {
        match data {
            Some(data) => {
                if let toml::Value::Table(value) = data {
                    let mut key = String::new();
                    name.format(&mut key, None)?;
                    Ok(value.get(&key))
                } else {
                    Ok(None)
                }
            }
            None => Ok(None),
        }
    }
}
