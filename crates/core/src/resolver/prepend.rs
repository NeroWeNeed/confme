use std::marker::PhantomData;

use crate::{
    name::{Join, Name},
    resolver::ConfigResolver,
};

pub struct Prepend<NameNode, Inner, Context, Metadata>(
    NameNode,
    Inner,
    PhantomData<Context>,
    PhantomData<Metadata>,
);
impl<NameNode, Inner, Value, Context, Metadata> ConfigResolver<Value>
    for Prepend<NameNode, Inner, Context, Metadata>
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
        let name = Join(self.0, &name);
        Ok(self.1.resolve(&name, context, metadata)?)
    }
}

pub trait PrependExt<Value, Context, Metadata>: Sized {
    fn prepend<N>(self, name: N) -> Prepend<N, Self, Context, Metadata>;
}

impl<Target, Value, Context, Metadata> PrependExt<Value, Context, Metadata> for Target
where
    Target: ConfigResolver<Value, Context = Context, Metadata = Metadata>,
{
    fn prepend<N>(self, name: N) -> Prepend<N, Self, Context, Metadata> {
        Prepend(name, self, PhantomData, PhantomData)
    }
}
