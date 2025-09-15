use std::marker::PhantomData;

use crate::{
    name::{Join, Name},
    resolver::ConfigResolver,
};

pub struct Append<NameNode, Inner, Context, Metadata>(
    NameNode,
    Inner,
    PhantomData<Context>,
    PhantomData<Metadata>,
);
impl<NameNode, Inner, Value, Context, Metadata> ConfigResolver<Value>
    for Append<NameNode, Inner, Context, Metadata>
where
    Inner: ConfigResolver<Value, Context = Context, Metadata = Metadata>,
    NameNode: Name + Clone,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = Inner::Error;

    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: Name,
    {
        let name = Join(&name, self.0);
        Ok(self.1.resolve(&name, context, metadata)?)
    }
}

pub trait AppendExt<Value, Context, Metadata>: Sized {
    fn append<N>(self, name: N) -> Append<N, Self, Context, Metadata>;
}

impl<Target, Value, Context, Metadata> AppendExt<Value, Context, Metadata> for Target
where
    Target: ConfigResolver<Value, Context = Context, Metadata = Metadata>,
{
    fn append<N>(self, name: N) -> Append<N, Self, Context, Metadata> {
        Append(name, self, PhantomData, PhantomData)
    }
}
