use std::marker::PhantomData;

use crate::accessor::ValueResolver;

/// Marker type used to signal data retrieved should be returned as-is. ValueResolver is
/// implemented to provider interoperability with the rest of the configuration system, but
/// resolvers referencing this type can and will often skip referencing the implementation.
#[derive(Debug)]
pub struct Content<Inner, From, Error, Context, Metadata>(
    Inner,
    PhantomData<From>,
    PhantomData<Error>,
    PhantomData<Context>,
    PhantomData<Metadata>,
);

impl<Inner, From, To, Error, Context, Metadata> ValueResolver<From, To>
    for Content<Inner, From, Error, Context, Metadata>
where
    Inner: ValueResolver<From, To, Context = Context, Metadata = Metadata, Error = Error>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = Error;

    fn resolve(
        self,
        context: &Self::Context,
        metadata: &Self::Metadata,
        value: From,
    ) -> Result<Option<To>, Self::Error> {
        self.0.resolve(context, metadata, value)
    }
}
pub const fn content<Resolver, From, To, Error, Context, Metadata>(
    resolver: Resolver,
) -> Content<Resolver, From, Error, Context, Metadata>
where
    Resolver: ValueResolver<From, To, Context = Context, Metadata = Metadata, Error = Error>,
{
    Content(resolver, PhantomData, PhantomData, PhantomData, PhantomData)
}
