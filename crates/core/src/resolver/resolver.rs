use crate::name::Name;

pub trait ConfigResolver<Value, Context, Metadata, Error> {
    type Error;
    type Output;
    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: Name;
}

pub trait ConfigStageContext {
    type Value;
    type Error;
    type Context;
    type Metadata;
}
