use crate::name::Name;

pub trait ConfigResolver<Value> {
    type Context;
    type Metadata;
    type Error;
    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: Name;
}
