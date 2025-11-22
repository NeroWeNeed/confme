use std::marker::PhantomData;

use crate::accessor::ValueResolver;

pub struct Map<F, Error>(F, PhantomData<Error>);
pub struct TryMap<F, Error>(F, PhantomData<Error>);

type FixedTryFn<Input, Output, Error, Context, Metadata> =
    for<'a> fn(Input, &'a Context, &'a Metadata) -> Result<Output, Error>;
type FixedFn<Input, Output, Context, Metadata> =
    for<'a> fn(Input, &'a Context, &'a Metadata) -> Output;

pub const fn map_from<Input, Output, Context, Metadata, Error>()
-> Map<FixedFn<Input, Output, Context, Metadata>, Error>
where
    Output: From<Input>,
{
    map(|value: Input, _, _| value.into())
}

pub const fn map_try_from<Input, Output, Context, Metadata, Error>()
-> TryMap<FixedTryFn<Input, Output, Output::Error, Context, Metadata>, Error>
where
    Output: TryFrom<Input>,
{
    try_map(|value: Input, _, _| Ok(value.try_into()?))
}

pub const fn map_parse<Value, Context, Metadata, Error>()
-> TryMap<FixedTryFn<String, Value, Value::Err, Context, Metadata>, Error>
where
    Value: std::str::FromStr,
    Error: From<Value::Err>,
{
    try_map(|value: String, _, _| value.parse())
}

impl<Handler, Input, Output, Context, Metadata, Error, FnError>
    ValueResolver<Input, Context, Metadata, Error> for TryMap<Handler, Error>
where
    Handler: for<'a> Fn(Input, &'a Context, &'a Metadata) -> Result<Output, FnError>,
    Error: From<FnError>,
{
    type Error = Error;

    type Output = Output;

    fn resolve(
        self,
        context: &Context,
        metadata: &Metadata,
        value: Input,
    ) -> Result<Self::Output, Self::Error> {
        Ok((self.0)(value, context, metadata)?)
    }
}
impl<Handler, From, To, Error, Context, Metadata> ValueResolver<From, Context, Metadata, Error>
    for Map<Handler, Error>
where
    Handler: for<'a> Fn(From, &'a Context, &'a Metadata) -> To,
{
    type Error = Error;

    type Output = To;

    fn resolve(
        self,
        context: &Context,
        metadata: &Metadata,
        value: From,
    ) -> Result<Self::Output, Self::Error> {
        Ok((self.0)(value, context, metadata))
    }
}

pub const fn try_map<Mapper, From, To, Context, Metadata, Error, MapperError>(
    handler: Mapper,
) -> TryMap<Mapper, Error>
where
    Mapper: for<'a> FnOnce(From, &'a Context, &'a Metadata) -> Result<To, MapperError>,
{
    TryMap(handler, PhantomData)
}
pub const fn map<Mapper, From, To, Context, Metadata, Error>(handler: Mapper) -> Map<Mapper, Error>
where
    Mapper: for<'a> FnOnce(From, &'a Context, &'a Metadata) -> To,
{
    Map(handler, PhantomData)
}
