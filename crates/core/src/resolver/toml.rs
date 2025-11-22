use crate::{
    accessor::{ValueResolver, data::Data},
    name::FnNameUntil,
    resolver::ConfigResolver,
};

pub trait TomlContext {
    fn root(&self) -> &toml::Value;
}

pub struct Toml<Handler>(Handler);

impl<Context, Metadata, Handler, Error, Value> ConfigResolver<Value, Context, Metadata, Error>
    for Toml<Data<Handler, toml::Value>>
where
    Data<Handler, toml::Value>:
        ValueResolver<toml::Value, Context, Metadata, Error, Output = Option<Value>>,
    Context: TomlContext,
    Error: From<
            <Data<Handler, toml::Value> as ValueResolver<
                toml::Value,
                Context,
                Metadata,
                Error,
            >>::Error,
        > + From<toml::de::Error>
        + From<std::fmt::Error>
{
    type Error = Error;

    type Output = Option<Value>;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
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

impl<Context, Metadata, Error> ConfigResolver<toml::Value, Context, Metadata, Error> for Toml<()>
where
    Context: TomlContext,
    Error: From<toml::de::Error> + From<std::fmt::Error>,
{
    type Error = Error;

    type Output = Option<toml::Value>;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        _metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        let root = context.root();

        if let Some(value) = TomlValueResolver.on(Some(&root), name)? {
            Ok(Some(value.clone()))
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
