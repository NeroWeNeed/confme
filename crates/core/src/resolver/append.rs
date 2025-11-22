use crate::{
    name::{Join, Name},
    resolver::ConfigResolver,
};

pub struct Append<NameNode, Inner>(NameNode, Inner);
impl<NameNode, Inner, Value, Context, Metadata, Error>
    ConfigResolver<Value, Context, Metadata, Error> for Append<NameNode, Inner>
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
        let name = Join(&name, self.0);
        Ok(self.1.resolve(&name, context, metadata)?)
    }
}

pub trait AppendExt: Sized {
    fn append<N>(self, name: N) -> Append<N, Self>;
}

impl<Target> AppendExt for Target {
    fn append<N>(self, name: N) -> Append<N, Self> {
        Append(name, self)
    }
}
