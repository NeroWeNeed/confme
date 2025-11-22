use crate::resolver::{ConfigResolver, required::error::ValueRequired};

pub struct Required<Resolver>(Resolver);

impl<Resolver, Value, Context, Metadata, Error> ConfigResolver<Value, Context, Metadata, Error>
    for Required<Resolver>
where
    Resolver: ConfigResolver<Value, Context, Metadata, Error, Output = Option<Value>>,
    Error: From<ValueRequired> + From<Resolver::Error>,
{
    type Error = Error;

    type Output = Value;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        match self.0.resolve(name, context, metadata)? {
            Some(value) => Ok(value.into()),
            None => Err(ValueRequired.into()),
        }
    }
}

pub trait RequiredExt<Value, Context, Metadata, Error>: Sized {
    fn required(self) -> Required<Self>;
}

impl<Target, Value, Context, Metadata, Error> RequiredExt<Value, Context, Metadata, Error>
    for Target
where
    Target: ConfigResolver<Value, Context, Metadata, Error, Output = Option<Value>>,
    Error: From<ValueRequired> + From<Target::Error>,
{
    fn required(self) -> Required<Self> {
        Required(self)
    }
}

pub mod error {
    use std::fmt::Display;

    #[derive(Debug, Clone, Copy)]
    pub struct ValueRequired;

    impl Display for ValueRequired {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("missing value")
        }
    }
    impl std::error::Error for ValueRequired {}
}
