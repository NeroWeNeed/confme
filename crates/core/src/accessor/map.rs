use std::{marker::PhantomData, str::FromStr};

use crate::accessor::ValueResolver;

pub struct Map<F, E, Context, Metadata>(
    pub(crate) F,
    PhantomData<E>,
    PhantomData<Context>,
    PhantomData<Metadata>,
);

pub type FromStrMap<Value, Context, Metadata> = Map<
    for<'a> fn(
        String,
        &'a Context,
        &'a Metadata,
    ) -> Result<Option<Value>, <Value as std::str::FromStr>::Err>,
    <Value as FromStr>::Err,
    Context,
    Metadata,
>;

pub type FromMap<From, To, Error, Context, Metadata> = Map<
    for<'a> fn(From, &'a Context, &'a Metadata) -> Result<Option<To>, Error>,
    Error,
    Context,
    Metadata,
>;

pub const fn map_from<Input, Output, Err, Context, Metadata>()
-> FromMap<Input, Output, Err, Context, Metadata>
where
    Output: From<Input>,
{
    map(|value: Input, _, _| Ok(Some(value.into())))
}

pub const fn map_parse<Value, Context, Metadata>() -> FromStrMap<Value, Context, Metadata>
where
    Value: std::str::FromStr,
{
    map(|value: String, _, _| Ok(Some(value.parse()?)))
}

impl<Handler, From, To, Error, Context, Metadata> ValueResolver<From, To>
    for Map<Handler, Error, Context, Metadata>
where
    Handler: for<'a> FnOnce(From, &'a Context, &'a Metadata) -> Result<Option<To>, Error>,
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
        Ok((self.0)(value, context, metadata)?)
    }
}
pub const fn map<F, From, To, Err, Context, Metadata>(handler: F) -> Map<F, Err, Context, Metadata>
where
    F: for<'a> FnOnce(From, &'a Context, &'a Metadata) -> Result<Option<To>, Err>,
{
    Map(handler, PhantomData, PhantomData, PhantomData)
}
