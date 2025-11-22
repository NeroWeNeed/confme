use std::marker::PhantomData;

use crate::accessor::ValueResolver;

/// Marker type used to signal data retrieved should be returned as-is. ValueResolver is
/// implemented to provider interoperability with the rest of the configuration system, but
/// resolvers referencing this type can and will often skip referencing the implementation.
#[derive(Debug)]
pub struct Content<Inner, Value>(Inner, PhantomData<Value>);

impl<Inner, Value, From, Context, Metadata, Error> ValueResolver<From, Context, Metadata, Error>
    for Content<Inner, Value>
where
    Inner: ValueResolver<From, Context, Metadata, Error>,
{
    type Error = Inner::Error;

    type Output = Inner::Output;

    fn resolve(
        self,
        context: &Context,
        metadata: &Metadata,
        value: From,
    ) -> Result<Self::Output, Self::Error> {
        self.0.resolve(context, metadata, value)
    }
}
pub const fn content<Resolver, Value>(resolver: Resolver) -> Content<Resolver, Value> {
    Content(resolver, PhantomData)
}
