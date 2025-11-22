use std::{convert::Infallible, num::ParseIntError, str::FromStr};

use confme_core::{
    accessor::{content::content, data::data, map::map_parse},
    resolver::{
        ConfigResolver,
        append::AppendExt,
        casing::UppercaseExt,
        default::default,
        env::env,
        one_of::{OneOfExt, error::MultipleValues},
        or::OrExt,
        prepend::PrependExt,
        required::{RequiredExt, error::ValueRequired},
    },
};
use confme_derive::Config;

#[derive(Config)]
#[config(resolver(resolve), context((Context, Error)))]
pub struct TestDerive {
    entity: i64,
}

pub struct Context {}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub enum Error {
    Format(#[from] std::fmt::Error),
    NotUnicode(#[from] confme_core::resolver::env::error::NotUnicode),
    ParseInt(#[from] ParseIntError),
    ValueRequired(#[from] ValueRequired),
    Io(#[from] std::io::Error),
    MultipleValues(#[from] MultipleValues),
}

fn resolve<Value, Context, Metadata>()
-> impl ConfigResolver<Value, Context, Metadata, Error, Output = Value, Error = Error>
where
    Value: FromStr + Default,
    Error: From<Value::Err> + From<std::io::Error>,
{
    env(content(map_parse()))
        .prepend("ENV")
        .append("FILE")
        .one_of(env(data(map_parse())).prepend("ENV"))
        .or(default())
        .uppercase()
        .required()
}

#[test]
fn d() {
    unsafe {
        std::env::set_var("ENV_ENTITY", "49");
        std::env::set_var("ENV_ENTITY_FILE", "tests/data/sample.txt");
    }

    let d = resolve::<i64, Context, ()>();
    let e = d.resolve(&"entity", &Context {}, &()).unwrap();
    println!("Value: {e}");
}
