use crate::resolver::ConfigResolver;

#[derive(Debug, Clone, Copy, Default)]
pub struct Default;

impl<Value, Context, Metadata, Error> ConfigResolver<Value, Context, Metadata, Error> for Default
where
    Value: std::default::Default,
{
    type Error = Error;

    type Output = Option<Value>;

    fn resolve<N>(
        self,
        _name: &N,
        _context: &Context,
        _metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        Ok(Some(Value::default()))
    }
}

pub const fn default() -> Default {
    Default
}
