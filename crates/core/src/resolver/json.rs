use std::marker::PhantomData;

use crate::{
    accessor::{ValueResolver, data::Data},
    name::FnNameUntil,
    resolver::ConfigResolver,
};

pub trait JsonContext {
    fn root(&self) -> &serde_json::Value;
}

pub struct Json<Inner, Error, Context, Metadata>(
    Inner,
    PhantomData<Error>,
    PhantomData<Context>,
    PhantomData<Metadata>,
);

impl<Context, Metadata, Error> ConfigResolver<serde_json::Value>
    for Json<(), Error, Context, Metadata>
where
    Context: JsonContext,
    Error: From<serde_json::Error> + From<std::fmt::Error>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = Error;

    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        _metadata: &Self::Metadata,
    ) -> Result<Option<serde_json::Value>, Self::Error>
    where
        N: crate::name::Name,
    {
        let root = context.root();

        if let Some(value) = JsonValueResolver.on(Some(&root), name)? {
            Ok(Some(value.clone()))
        } else {
            Ok(None)
        }
    }
}

impl<Context, Metadata, Handler, OuterError, InnerError, Value> ConfigResolver<Value>
    for Json<
        Data<Handler, serde_json::Value, InnerError, Context, Metadata>,
        OuterError,
        Context,
        Metadata,
    >
where
    Data<Handler, serde_json::Value, InnerError, Context, Metadata>: ValueResolver<
            serde_json::Value,
            Value,
            Context = Context,
            Metadata = Metadata,
            Error = InnerError,
        >,
    Context: JsonContext,
    OuterError: From<InnerError> + From<serde_json::Error> + From<std::fmt::Error>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = OuterError;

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

        if let Some(value) = JsonValueResolver.on(Some(&root), name)? {
            Ok(self.0.resolve(context, metadata, value.clone())?)
        } else {
            Ok(None)
        }
    }
}
struct JsonValueResolver;
impl<'b> FnNameUntil<Option<&'b serde_json::Value>, std::fmt::Error> for JsonValueResolver {
    fn on<'a, N>(
        &self,
        data: Option<&'b serde_json::Value>,
        name: &N,
    ) -> Result<Option<&'b serde_json::Value>, std::fmt::Error>
    where
        N: crate::name::Name,
    {
        match data {
            Some(data) => {
                if let serde_json::Value::Object(value) = data {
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

/// Creates a json resolver with the provided resolver.
pub fn json<Resolver, Err, Context, Metadata>(
    resolver: Resolver,
) -> Json<Resolver, Err, Context, Metadata> {
    Json(resolver, PhantomData, PhantomData, PhantomData)
}
