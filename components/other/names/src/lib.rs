//! Component providing human-readable names for my status-server.

#![cfg_attr(not(debug_assertions), deny(missing_docs))]
#![cfg_attr(debug_assertions, warn(missing_docs))]
#![warn(clippy::pedantic)]
#![warn(clippy::complexity, clippy::suspicious, clippy::perf, clippy::style, clippy::allow_attributes_without_reason)]
#![allow(
    clippy::needless_continue,
    reason = "adding a `continue` often makes the code easier to read."
)]
#![allow(
    clippy::missing_errors_doc,
    clippy::doc_markdown,
    reason = "don't want these lints."
)]
#![cfg_attr(not(debug_assertions), deny(clippy::undocumented_unsafe_blocks))]
#![cfg_attr(debug_assertions, warn(clippy::undocumented_unsafe_blocks))]

#[macro_use]
extern crate tracing;

use std::collections::HashMap;
use bytecode::ByteCode;
use base::{Handle, InitHandle};

/// Very simple component allowing the configuration of names for elements.
///
/// This is literally just a component so that you can do:
/// ```toml
/// [names]
/// foo = "Foo"
/// bar = "Bar"
/// ```
/// and then have the attribute `name` of `foo` be "Foo".
/// This is intended for use by other components to have a nicer display the elements, since the ids
/// can sometimes be not very nice to read.
pub struct Names {
    config: HashMap<Box<str>, Box<str>>,
    handle: Handle,
}
impl base::Component for Names {
    const ID: &'static str = "names";
    type Config = HashMap<Box<str>, Box<str>>;
    type ConfigError = !;

    fn new(config: Self::Config, handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self { config, handle })
    }
    fn init(&mut self, _init_handle: InitHandle, _handle: Handle) -> Result<(), Self::InitializationError> {
        for (elem, name) in &self.config {
            self.handle.set_attribute(elem, "name", ByteCode::String(name.to_string()));
        }
        debug!("set names");
        Ok(())
    }

    type InitializationError = !;

    fn reconfigure(&mut self, mut config: Self::Config) -> Result<(), Self::ConfigError> {
        std::mem::swap(&mut config, &mut self.config);
        for key in config.keys()
            .filter(|k| !self.config.contains_key(*k)) {
            self.handle.delete_attribute(key, "name", false);
        }
        for (id, name) in self.config.iter()
            .filter(|(k, _)| !config.contains_key(*k)) {
            self.handle.set_attribute(id, "name", ByteCode::String(name.to_string()));
        }
        Ok(())
    }
}
#[cfg(test)]
mod test {
    use toml::toml;
    use super::*;
    use utilities::parse_test;

    parse_test!(empty(HashMap<Box<str>, Box<str>>): toml::Table::new() => HashMap::<Box<str>, Box<str>>::default());
    parse_test!(with_names(HashMap<Box<str>, Box<str>>): toml!{
        foo = "Foo"
        bar = "Bar"
    } => HashMap::from([
        (Box::<str>::from("foo"), Box::<str>::from("Foo")),
        (Box::from("bar"), Box::from("Bar")),
    ]));
    parse_test!(invalid_nested(HashMap<Box<str>, Box<str>>): toml!{
        foo = "Foo"
        bar = "Bar"
        smth.invalid = "Invalid"
    } => error);
}
