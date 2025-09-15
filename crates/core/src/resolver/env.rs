use std::{env::VarError, ffi::OsString, marker::PhantomData, path::PathBuf};

use crate::{
    accessor::{ValueResolver, content::Content, data::Data},
    resolver::ConfigResolver,
};

pub struct Env<Inner, Error, Context, Metadata>(
    Inner,
    PhantomData<Error>,
    PhantomData<Context>,
    PhantomData<Metadata>,
);

impl<Context, Metadata, Value, Handler, OuterError, InnerError> ConfigResolver<Value>
    for Env<Data<Handler, String, InnerError, Context, Metadata>, OuterError, Context, Metadata>
where
    Data<Handler, String, InnerError, Context, Metadata>:
        ValueResolver<String, Value, Context = Context, Metadata = Metadata, Error = InnerError>,
    OuterError: From<std::fmt::Error> + From<InnerError> + From<error::NotUnicode>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = OuterError;

    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;
        match std::env::var(&key) {
            Ok(value) => Ok(self.0.resolve(context, metadata, value)?),
            Err(err) => match err {
                VarError::NotPresent => Ok(None),
                VarError::NotUnicode(_) => Err(error::NotUnicode.into()),
            },
        }
    }
}

impl<Context, Metadata, Value, Handler, OuterError, InnerError> ConfigResolver<Value>
    for Env<Data<Handler, OsString, InnerError, Context, Metadata>, OuterError, Context, Metadata>
where
    Data<Handler, OsString, InnerError, Context, Metadata>:
        ValueResolver<OsString, Value, Context = Context, Metadata = Metadata, Error = InnerError>,
    OuterError: From<std::fmt::Error> + From<InnerError>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = OuterError;

    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;
        match std::env::var_os(&key) {
            Some(value) => Ok(self.0.resolve(context, metadata, value)?),
            None => Ok(None),
        }
    }
}

impl<Context, Metadata, Value, Handler, OuterError, InnerError> ConfigResolver<Value>
    for Env<Data<Handler, PathBuf, InnerError, Context, Metadata>, OuterError, Context, Metadata>
where
    Data<Handler, PathBuf, InnerError, Context, Metadata>:
        ValueResolver<PathBuf, Value, Context = Context, Metadata = Metadata, Error = InnerError>,
    OuterError: From<std::fmt::Error> + From<InnerError> + From<error::NotUnicode>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = OuterError;

    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;
        match std::env::var_os(&key) {
            Some(value) => {
                Ok(self
                    .0
                    .resolve(context, metadata, std::path::Path::new(&value).into())?)
            }
            None => Ok(None),
        }
    }
}

impl<Context, Metadata, Value, Handler, OuterError, InnerError> ConfigResolver<Value>
    for Env<Content<Handler, Vec<u8>, InnerError, Context, Metadata>, OuterError, Context, Metadata>
where
    Content<Handler, Vec<u8>, InnerError, Context, Metadata>:
        ValueResolver<Vec<u8>, Value, Context = Context, Metadata = Metadata, Error = InnerError>,
    OuterError: From<std::fmt::Error> + From<std::io::Error> + From<InnerError>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = OuterError;

    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;
        match std::env::var_os(&key) {
            Some(value) => {
                let content = std::fs::read(std::path::Path::new(&value))?;
                Ok(self.0.resolve(context, metadata, content)?)
            }
            None => Ok(None),
        }
    }
}

impl<Context, Metadata, Value, Handler, OuterError, InnerError> ConfigResolver<Value>
    for Env<Content<Handler, String, InnerError, Context, Metadata>, OuterError, Context, Metadata>
where
    Content<Handler, String, InnerError, Context, Metadata>:
        ValueResolver<String, Value, Context = Context, Metadata = Metadata, Error = InnerError>,
    OuterError: From<std::fmt::Error> + From<std::io::Error> + From<InnerError>,
{
    type Context = Context;

    type Metadata = Metadata;

    type Error = OuterError;

    fn resolve<N>(
        self,
        name: &N,
        context: &Self::Context,
        metadata: &Self::Metadata,
    ) -> Result<Option<Value>, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;
        match std::env::var_os(&key) {
            Some(value) => {
                let content = std::fs::read_to_string(std::path::Path::new(&value))?;
                Ok(self.0.resolve(context, metadata, content)?)
            }
            None => Ok(None),
        }
    }
}

/// Creates an environment variable resolver, with the provided [ValueResolver].
/// Supported Channels:
///  - [Data] - Channel for retrieving content stored in an environment variable.
///     - [std::str::String]
///     - [std::path::PathBuf]
///     - [std::ffi::OsString]
///  - [Content] - Channel for retrieving content from a file that the environment variable points
///  to.
///     - [std::str::String]
///     - [std::vec::Vec<u8>]
pub const fn env<ValueResolver, Err, Context, Metadata>(
    resolver: ValueResolver,
) -> Env<ValueResolver, Err, Context, Metadata>
where
    Err: From<std::fmt::Error>,
{
    Env(resolver, PhantomData, PhantomData, PhantomData)
}

pub mod error {
    use std::fmt::Display;

    #[derive(Debug)]
    pub struct NotUnicode;

    impl Display for NotUnicode {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("not valid unicode")
        }
    }
    impl std::error::Error for NotUnicode {}
}
