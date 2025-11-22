use std::char::{ToLowercase, ToUppercase};

macro_rules! casing_resolver {
    ($name:ident,$param:ty,$ext_name:ident,$ext_fn:ident) => {
        pub struct $name<Inner>(Inner);

        impl<Inner, Value, Context, Metadata, Error>
            crate::resolver::ConfigResolver<Value, Context, Metadata, Error> for $name<Inner>
        where
            Inner: crate::resolver::ConfigResolver<Value, Context, Metadata, Error>,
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
                N: crate::name::Name,
            {
                let name = crate::name::Transform(&name, std::marker::PhantomData::<$param>);
                Ok(self.0.resolve(&name, context, metadata)?)
            }
        }

        pub trait $ext_name: Sized {
            fn $ext_fn(self) -> $name<Self>;
        }

        impl<Target> $ext_name for Target {
            fn $ext_fn(self) -> $name<Self> {
                $name(self)
            }
        }
    };
}

casing_resolver!(Uppercase, ToUppercase, UppercaseExt, uppercase);
casing_resolver!(Lowercase, ToLowercase, LowercaseExt, lowercase);
