/// Represents a Value Resolution step in the configuration pipeline. These are often chained
/// together after a value source is found from config resolution, and signals the final steps in
/// processing the value, such as deserialization.
pub trait ValueResolver<From, Context, Metadata, Error> {
    type Output;
    type Error;

    fn resolve(
        self,
        context: &Context,
        metadata: &Metadata,
        value: From,
    ) -> Result<Self::Output, Self::Error>;
}
