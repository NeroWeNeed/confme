use std::marker::PhantomData;

use crate::resolver::ConfigResolver;

pub struct Branch<L, R, E, Context, Metadata>(
    L,
    R,
    PhantomData<E>,
    PhantomData<Context>,
    PhantomData<Metadata>,
);
impl<L, R, E, Context, Metadata, Value> ConfigResolver<Value> for Branch<L, R, E, Context, Metadata>
where
    L: ConfigResolver<Value, Context = Context, Metadata = Metadata>,
    R: ConfigResolver<Value, Context = Context, Metadata = Metadata>,
    E: From<L::Error> + From<R::Error>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = E;

    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: crate::name::Name,
    {
        if let Some(value) = self.0.resolve(name, context, metadata)? {
            Ok(Some(value))
        } else {
            Ok(self.1.resolve(name, context, metadata)?)
        }
    }
}

pub const fn or<
    LeftResolver,
    RightResolver,
    Value,
    LeftError,
    RightError,
    Error,
    Context,
    Metadata,
>(
    left: LeftResolver,
    right: RightResolver,
) -> Branch<LeftResolver, RightResolver, Error, Context, Metadata>
where
    LeftResolver: ConfigResolver<Value, Context = Context, Metadata = Metadata, Error = LeftError>,
    RightResolver:
        ConfigResolver<Value, Context = Context, Metadata = Metadata, Error = RightError>,
    Error: From<LeftError> + From<RightError>,
{
    Branch(left, right, PhantomData, PhantomData, PhantomData)
}

pub trait BranchExt<Value, LeftError, Context, Metadata>: Sized {
    fn or<Resolver, RightError, Error>(
        self,
        other: Resolver,
    ) -> Branch<Self, Resolver, Error, Context, Metadata>
    where
        Resolver: ConfigResolver<Value, Context = Context, Metadata = Metadata, Error = RightError>,
        Error: From<RightError> + From<LeftError>;
}
impl<Target, Value, LeftError, Context, Metadata> BranchExt<Value, LeftError, Context, Metadata>
    for Target
where
    Target: ConfigResolver<Value, Context = Context, Metadata = Metadata, Error = LeftError>,
{
    fn or<Resolver, RightError, Error>(
        self,
        other: Resolver,
    ) -> Branch<Self, Resolver, Error, Context, Metadata>
    where
        Resolver: ConfigResolver<Value, Context = Context, Metadata = Metadata, Error = RightError>,
        Error: From<RightError> + From<LeftError>,
    {
        Branch(self, other, PhantomData, PhantomData, PhantomData)
    }
}
