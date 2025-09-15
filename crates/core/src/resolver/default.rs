use std::marker::PhantomData;

use crate::resolver::ConfigResolver;

pub struct Default<Error, Context, Metadata>(
    PhantomData<Error>,
    PhantomData<Context>,
    PhantomData<Metadata>,
);
impl<Error, Context, Metadata> std::default::Default for Default<Error, Context, Metadata> {
    fn default() -> Self {
        Self(PhantomData, PhantomData, PhantomData)
    }
}
impl<Value, Error, Context, Metadata> ConfigResolver<Value> for Default<Error, Context, Metadata>
where
    Value: std::default::Default,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = Error;

    fn resolve<N>(
        self,
        _name: &N,
        _context: &Self::Context,
        _metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: crate::name::Name,
    {
        Ok(Some(Value::default()))
    }
}

pub const fn default<Error, Context, Metadata>() -> Default<Error, Context, Metadata> {
    Default(PhantomData, PhantomData, PhantomData)
}
