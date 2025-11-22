use crate::resolver::{ConfigResolver, one_of::error::MultipleValues};

pub struct OneOf<L, R>(L, R);

pub trait OneOfExt: Sized {
    fn one_of<Resolver>(self, other: Resolver) -> OneOf<Self, Resolver>;
}
impl<Target> OneOfExt for Target {
    fn one_of<Resolver>(self, other: Resolver) -> OneOf<Self, Resolver> {
        OneOf(self, other)
    }
}

impl<L, R, Value, Context, Metadata, Error> ConfigResolver<Value, Context, Metadata, Error>
    for OneOf<L, R>
where
    L: ConfigResolver<Value, Context, Metadata, Error, Output = Option<Value>>,
    Error: From<L::Error> + From<R::Error> + From<MultipleValues>,
    R: ConfigResolver<Value, Context, Metadata, Error, Output = Option<Value>>,
{
    type Error = Error;

    type Output = Option<Value>;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        match (
            self.0.resolve(name, context, metadata)?,
            self.1.resolve(name, context, metadata)?,
        ) {
            (None, None) => Ok(None),
            (None, v @ Some(_)) => Ok(v),
            (v @ Some(_), None) => Ok(v),
            (Some(_), Some(_)) => Err(MultipleValues.into()),
        }
    }
}
pub mod error {
    use std::fmt::Display;

    #[derive(Debug)]
    pub struct MultipleValues;

    impl Display for MultipleValues {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("multiple values")
        }
    }
    impl std::error::Error for MultipleValues {}
}
