use crate::{
    accessor::{ValueResolver, data::Data},
    name::FnNameUntil,
    resolver::ConfigResolver,
};

pub trait JsonContext {
    fn root(&self) -> &serde_json::Value;
}

pub struct Json<Inner>(Inner);

impl<Context, Metadata, Error> ConfigResolver<serde_json::Value, Context, Metadata, Error>
    for Json<()>
where
    Context: JsonContext,
    Error: From<serde_json::Error> + From<std::fmt::Error>,
{
    type Error = Error;

    type Output = Option<serde_json::Value>;

    fn resolve<N>(
        self,
        name: &N,
        context: &Context,
        _metadata: &Metadata,
    ) -> Result<Self::Output, Self::Error>
    where
        N: crate::name::Name,
    {
        let root = context.root();

        if let Some(value) = JsonValueResolver.on(Some(&root), name)? {
            Ok(Some(value.clone()))
        } else {
            Ok(None)
        }
    }
}

impl<Context, Metadata, Handler, Error, Value> ConfigResolver<Value, Context, Metadata, Error>
    for Json<Data<Handler, serde_json::Value>>
where
    Data<Handler, serde_json::Value>:
        ValueResolver<serde_json::Value, Context, Metadata, Error, Output = Option<Value>>,
    Context: JsonContext,
    Error: From<
            <Data<Handler, serde_json::Value> as ValueResolver<
                serde_json::Value,
                Context,
                Metadata,
                Error,
            >>::Error,
        > + From<serde_json::Error>
        + From<std::fmt::Error>,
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
        let root = context.root();

        if let Some(value) = JsonValueResolver.on(Some(&root), name)? {
            Ok(self.0.resolve(context, metadata, value.clone())?)
        } else {
            Ok(None)
        }
    }
}
struct JsonValueResolver;
impl<'b> FnNameUntil<Option<&'b serde_json::Value>, std::fmt::Error> for JsonValueResolver {
    fn on<'a, N>(
        &self,
        data: Option<&'b serde_json::Value>,
        name: &N,
    ) -> Result<Option<&'b serde_json::Value>, std::fmt::Error>
    where
        N: crate::name::Name,
    {
        match data {
            Some(data) => {
                if let serde_json::Value::Object(value) = data {
                    let mut key = String::new();
                    name.format(&mut key, None)?;
                    Ok(value.get(&key))
                } else {
                    Ok(None)
                }
            }
            None => Ok(None),
        }
    }
}

/// Creates a json resolver with the provided resolver.
pub fn json<Resolver>(resolver: Resolver) -> Json<Resolver> {
    Json(resolver)
}
