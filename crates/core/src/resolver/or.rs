use crate::resolver::ConfigResolver;

pub struct Or<L, R>(L, R);

pub trait OrExt: Sized {
    fn or<Resolver>(self, other: Resolver) -> Or<Self, Resolver>;
}
impl<Target> OrExt for Target {
    fn or<Resolver>(self, other: Resolver) -> Or<Self, Resolver> {
        Or(self, other)
    }
}

impl<L, R, Value, Context, Metadata, Error> ConfigResolver<Value, Context, Metadata, Error>
    for Or<L, R>
where
    L: ConfigResolver<Value, Context, Metadata, Error, Output = Option<Value>>,
    Error: From<L::Error> + From<R::Error>,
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
        if let Some(value) = self.0.resolve(name, context, metadata)? {
            Ok(Some(value))
        } else {
            Ok(self.1.resolve(name, context, metadata)?)
        }
    }
}
