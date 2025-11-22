use std::{env::VarError, ffi::OsString, path::PathBuf};

use crate::{
    accessor::{ValueResolver, content::Content, data::Data},
    resolver::ConfigResolver,
};

pub struct Env<Inner>(Inner);

impl<Value, Context, Metadata, Handler, Error> ConfigResolver<Value, Context, Metadata, Error>
    for Env<Data<Handler, String>>
where
    Data<Handler, String>: ValueResolver<String, Context, Metadata, Error>,
    Error: From<std::fmt::Error>
        + From<<Data<Handler, String> as ValueResolver<String, Context, Metadata, Error>>::Error>
        + From<error::NotUnicode>,
{
    type Error = Error;

    type Output =
        Option<<Data<Handler, String> as ValueResolver<String, Context, Metadata, Error>>::Output>;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;
        match std::env::var(&key) {
            Ok(value) => Ok(Some(self.0.resolve(context, metadata, value)?)),
            Err(err) => match err {
                VarError::NotPresent => Ok(None),
                VarError::NotUnicode(_) => Err(error::NotUnicode.into()),
            },
        }
    }
}

impl<Value, Context, Metadata, Error, Handler> ConfigResolver<Value, Context, Metadata, Error>
    for Env<Data<Handler, OsString>>
where
    Data<Handler, OsString>: ValueResolver<OsString, Context, Metadata, Error>,
    Error: From<std::fmt::Error>
        + From<<Data<Handler, OsString> as ValueResolver<OsString, Context, Metadata, Error>>::Error>,
{
    type Error = Error;

    type Output = Option<
        <Data<Handler, OsString> as ValueResolver<OsString, Context, Metadata, Error>>::Output,
    >;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;
        match std::env::var_os(&key) {
            Some(value) => Ok(Some(self.0.resolve(context, metadata, value)?)),
            None => Ok(None),
        }
    }
}

impl<Value, Context, Metadata, Error, Handler> ConfigResolver<Value, Context, Metadata, Error>
    for Env<Data<Handler, PathBuf>>
where
    Data<Handler, PathBuf>: ValueResolver<PathBuf, Context, Metadata, Error>,
    Error: From<std::fmt::Error>
        + From<<Data<Handler, PathBuf> as ValueResolver<PathBuf, Context, Metadata, Error>>::Error>
        + From<error::NotUnicode>,
{
    type Error = Error;

    type Output = Option<
        <Data<Handler, PathBuf> as ValueResolver<PathBuf, Context, Metadata, Error>>::Output,
    >;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;
        match std::env::var_os(&key) {
            Some(value) => Ok(Some(self.0.resolve(
                context,
                metadata,
                std::path::Path::new(&value).into(),
            )?)),
            None => Ok(None),
        }
    }
}

impl<Value, Context, Metadata, Error, Handler> ConfigResolver<Value, Context, Metadata, Error>
    for Env<Content<Handler, Vec<u8>>>
where
    Content<Handler, Vec<u8>>: ValueResolver<Vec<u8>, Context, Metadata, Error>,
    Error: From<std::fmt::Error>
        + From<std::io::Error>
        + From<<Content<Handler, Vec<u8>> as ValueResolver<Vec<u8>, Context, Metadata, Error>>::Error>,
{
    type Error = Error;

    type Output = Option<
        <Content<Handler, Vec<u8>> as ValueResolver<Vec<u8>, Context, Metadata, Error>>::Output,
    >;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;

        match std::env::var_os(&key) {
            Some(value) => {
                let content = std::fs::read(std::path::Path::new(&value))?;
                Ok(Some(self.0.resolve(context, metadata, content)?))
            }
            None => Ok(None),
        }
    }
}

impl<Value, Context, Metadata, Error, Handler> ConfigResolver<Value, Context, Metadata, Error>
    for Env<Content<Handler, String>>
where
    Content<Handler, String>: ValueResolver<String, Context, Metadata, Error>,
    Error: From<std::fmt::Error>
        + From<std::io::Error>
        + From<<Content<Handler, String> as ValueResolver<String, Context, Metadata, Error>>::Error>,
{
    type Error = Error;

    type Output = Option<
        <Content<Handler, String> as ValueResolver<String, Context, Metadata, Error>>::Output,
    >;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        let mut key = String::new();
        name.format(&mut key, Some('_'))?;
        match std::env::var_os(&key) {
            Some(value) => {
                let content = std::fs::read_to_string(std::path::Path::new(&value))?
                    .trim()
                    .to_string();
                Ok(Some(self.0.resolve(context, metadata, content)?))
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
pub const fn env<ValueResolver>(resolver: ValueResolver) -> Env<ValueResolver> {
    Env(resolver)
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
