use std::marker::PhantomData;

use crate::resolver::{ConfigResolver, required::error::ValueRequired};

pub struct Required<Resolver, Value, Error, Context, Metadata>(
    Resolver,
    PhantomData<Value>,
    PhantomData<Error>,
    PhantomData<Context>,
    PhantomData<Metadata>,
);
impl<Resolver, Value, Error, Context, Metadata> Required<Resolver, Value, Error, Context, Metadata>
where
    Resolver: ConfigResolver<Value, Context = Context, Metadata = Metadata, Error = Error>,
{
    pub fn resolve<N, Err>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Value, Err>
    where
        N: crate::name::Name,
        Err: From<Resolver::Error> + From<ValueRequired>,
    {
        match self.0.resolve(name, context, metadata)? {
            Some(value) => Ok(value),
            None => Err(ValueRequired.into()),
        }
    }
}
impl<Resolver, Value, InnerError, OuterError, Context, Metadata> ConfigResolver<Value>
    for Required<Resolver, Value, OuterError, Context, Metadata>
where
    Resolver: ConfigResolver<Value, Context = Context, Metadata = Metadata, Error = InnerError>,
    OuterError: From<InnerError> + From<ValueRequired>,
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
        match self.0.resolve(name, context, metadata)? {
            Some(value) => Ok(Some(value)),
            None => Err(ValueRequired.into()),
        }
    }
}
pub mod error {
    use std::fmt::Display;

    #[derive(Debug)]
    pub struct ValueRequired;

    impl Display for ValueRequired {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("missing value")
        }
    }
    impl std::error::Error for ValueRequired {}
}
