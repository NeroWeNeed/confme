use crate::resolver::ConfigResolver;

pub struct Const<Value>(Value);
impl<Value, Context, Metadata, Error> ConfigResolver<Value, Context, Metadata, Error>
    for Const<Value>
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
        Ok(Some(self.0))
    }
}
pub fn constant<Value>(value: Value) -> Const<Value> {
    Const(value)
}
