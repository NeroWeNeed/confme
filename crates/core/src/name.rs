use std::{
    borrow::Cow,
    char::{ToLowercase, ToUppercase},
    fmt::Write,
    marker::PhantomData,
};

pub trait Name {
    fn format(&self, f: &mut dyn Write, delimiter: Option<char>) -> std::fmt::Result;
    fn on<F, D>(&self, data: &mut D, handler: &F)
    where
        F: FnName<D>;
    fn on_until<F, D, E>(&self, data: D, handler: &F) -> Result<D, E>
    where
        F: FnNameUntil<D, E>;
}
impl<'a, N> Name for &'a N
where
    N: Name,
{
    fn format(&self, f: &mut dyn Write, delimiter: Option<char>) -> std::fmt::Result {
        (*self).format(f, delimiter)
    }

    fn on<F, D>(&self, data: &mut D, handler: &F)
    where
        F: FnName<D>,
    {
        (*self).on(data, handler)
    }

    fn on_until<F, D, E>(&self, data: D, handler: &F) -> Result<D, E>
    where
        F: FnNameUntil<D, E>,
    {
        (*self).on_until(data, handler)
    }
}
pub trait FnName<Data> {
    fn on<N>(&self, data: &mut Data, name: &N)
    where
        N: Name;
}
pub trait FnNameUntil<Data, Error> {
    fn on<N>(&self, data: Data, name: &N) -> Result<Data, Error>
    where
        N: Name;
}

pub trait NameExt<'a> {
    fn suffix<V>(self, value: V) -> Join<Self, V>
    where
        V: Name,
        Self: Sized;
    fn prefix<V>(self, value: V) -> Join<V, Self>
    where
        V: Name,
        Self: Sized;
}
impl<'a, T> NameExt<'a> for T
where
    T: Name,
{
    fn suffix<V>(self, value: V) -> Join<Self, V>
    where
        V: Name,
    {
        Join(self, value)
    }

    fn prefix<V>(self, value: V) -> Join<V, Self>
    where
        V: Name,
    {
        Join(value, self)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Join<L, R>(pub(crate) L, pub(crate) R);
#[derive(Debug, Clone, Copy)]
pub struct Transform<I, T>(pub(crate) I, pub(crate) PhantomData<T>);

impl<I> Name for Transform<I, ToUppercase>
where
    I: Name,
{
    fn format(&self, f: &mut dyn Write, delimiter: Option<char>) -> std::fmt::Result {
        let mut v = String::new();
        (&self.0).format(&mut v, delimiter)?;
        let v = v.to_uppercase();
        f.write_str(&v)?;
        Ok(())
    }

    fn on<F, D>(&self, data: &mut D, handler: &F)
    where
        F: FnName<D>,
    {
        (&self.0).on(data, handler);
    }

    fn on_until<F, D, E>(&self, data: D, handler: &F) -> Result<D, E>
    where
        F: FnNameUntil<D, E>,
    {
        (&self.0).on_until(data, handler)
    }
}

impl<I> Name for Transform<I, ToLowercase>
where
    I: Name,
{
    fn format(&self, f: &mut dyn Write, delimiter: Option<char>) -> std::fmt::Result {
        let mut v = String::new();
        (&self.0).format(&mut v, delimiter)?;
        let v = v.to_lowercase();
        f.write_str(&v)?;
        Ok(())
    }

    fn on<F, D>(&self, data: &mut D, handler: &F)
    where
        F: FnName<D>,
    {
        (&self.0).on(data, handler);
    }

    fn on_until<F, D, E>(&self, data: D, handler: &F) -> Result<D, E>
    where
        F: FnNameUntil<D, E>,
    {
        (&self.0).on_until(data, handler)
    }
}

impl<L, R> Name for Join<L, R>
where
    L: Name,
    R: Name,
{
    fn format(&self, f: &mut dyn Write, delimiter: Option<char>) -> std::fmt::Result {
        (&self.0).format(f, delimiter)?;
        if let Some(delimiter) = delimiter {
            f.write_char(delimiter)?;
        }
        (&self.1).format(f, delimiter)?;
        Ok(())
    }

    fn on<F, D>(&self, data: &mut D, handler: &F)
    where
        F: FnName<D>,
    {
        (&self.0).on(data, handler);
        (&self.1).on(data, handler);
    }

    fn on_until<F, D, E>(&self, data: D, handler: &F) -> Result<D, E>
    where
        F: FnNameUntil<D, E>,
    {
        (&self.1).on_until((&self.0).on_until(data, handler)?, handler)
    }
}
impl<'a> Name for &'a str {
    fn format(&self, f: &mut dyn Write, _delimiter: Option<char>) -> std::fmt::Result {
        f.write_str(self)
    }

    fn on<F, D>(&self, data: &mut D, handler: &F)
    where
        F: FnName<D>,
    {
        handler.on(data, self);
    }

    fn on_until<F, D, E>(&self, data: D, handler: &F) -> Result<D, E>
    where
        F: FnNameUntil<D, E>,
    {
        handler.on(data, self)
    }
}
impl Name for String {
    fn format(&self, f: &mut dyn Write, _delimiter: Option<char>) -> std::fmt::Result {
        f.write_str(self)
    }
    fn on<F, D>(&self, data: &mut D, handler: &F)
    where
        F: FnName<D>,
    {
        handler.on(data, self);
    }
    fn on_until<F, D, E>(&self, data: D, handler: &F) -> Result<D, E>
    where
        F: FnNameUntil<D, E>,
    {
        handler.on(data, self)
    }
}
impl<'a> Name for Cow<'a, str> {
    fn format(&self, f: &mut dyn Write, _delimiter: Option<char>) -> std::fmt::Result {
        f.write_str(self)
    }
    fn on<F, D>(&self, data: &mut D, handler: &F)
    where
        F: FnName<D>,
    {
        handler.on(data, self);
    }
    fn on_until<F, D, E>(&self, data: D, handler: &F) -> Result<D, E>
    where
        F: FnNameUntil<D, E>,
    {
        handler.on(data, self)
    }
}
