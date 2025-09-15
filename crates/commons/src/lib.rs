pub trait ConfigRoot<Context, Error>: Sized {
    fn resolve(context: Context) -> Result<Self, Error>;
}

pub trait AsyncConfigRoot<Context, Error>: Sized {
    fn resolve(context: Context) -> impl Future<Output = Result<Self, Error>>;
}
