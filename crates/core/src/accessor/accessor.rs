/// Represents a Value Resolution step in the configuration pipeline. These are often chained
/// together after a value source is found from config resolution, and signals the final steps in
/// processing the value, such as deserialization.
pub trait ValueResolver<From, To> {
    type Context;
    type Metadata;
    type Error;
    fn resolve(
        self,
        context: &Self::Context,
        metadata: &Self::Metadata,
        value: From,
    ) -> Result<Option<To>, Self::Error>;
}
