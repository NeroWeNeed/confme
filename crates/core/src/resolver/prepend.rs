use crate::{
    name::{Join, Name},
    resolver::ConfigResolver,
};

pub struct Prepend<NameNode, Inner>(NameNode, Inner);
impl<NameNode, Inner, Value, Context, Metadata, Error>
    ConfigResolver<Value, Context, Metadata, Error> for Prepend<NameNode, Inner>
where
    Inner: ConfigResolver<Value, Context, Metadata, Error>,
    NameNode: Name + Clone,
{
    type Error = Inner::Error;

    type Output = Inner::Output;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: Name,
    {
        let name = Join(self.0, &name);
        Ok(self.1.resolve(&name, context, metadata)?)
    }
}

pub trait PrependExt: Sized {
    fn prepend<N>(self, name: N) -> Prepend<N, Self>;
}

impl<Target> PrependExt for Target {
    fn prepend<N>(self, name: N) -> Prepend<N, Self> {
        Prepend(name, self)
    }
}
