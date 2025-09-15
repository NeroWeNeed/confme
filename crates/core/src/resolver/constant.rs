use std::marker::PhantomData;

use crate::resolver::ConfigResolver;

pub struct Const<Value, Error, Context, Metadata>(
    Value,
    PhantomData<Context>,
    PhantomData<Metadata>,
    PhantomData<Error>,
);
impl<Value, Error, Context, Metadata> ConfigResolver<Value>
    for Const<Value, Error, Context, Metadata>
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
        Ok(Some(self.0))
    }
}
pub fn constant<Value, Error, Context, Metadata>(
    value: Value,
) -> Const<Value, Error, Context, Metadata> {
    Const(value, PhantomData, PhantomData, PhantomData)
}
