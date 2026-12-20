//! Component providing historization for my status server.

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

mod db_conn;

use std::collections::HashMap;
use base::{Handle, InitHandle, Notification};
use std::sync::Arc;
use parking_lot::RwLock;
use utilities::filter::Filter;
use crate::db_conn::Conn;
pub use crate::db_conn::{DbConfig, RetrieveHistoryError};

/// An entry in the history.
pub struct HistoryEntry {
    /// The timestamp of the change.
    pub timestamp: jiff::Timestamp,
    /// The value of the change.
    ///
    /// [`None`] means that the attribute was deleted.
    pub value: Option<bytecode::ByteCode>,
}
/// History of a single attribute.
pub type AttributeHistory = Vec<HistoryEntry>;
/// History of a single element.
pub type ElementHistory = HashMap<Box<str>, AttributeHistory>;
/// History of all elements & attributes.
pub type GlobalHistory = HashMap<Box<str>, ElementHistory>;

/// Configuration for the [`History`] component.
#[derive(Clone, Default, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Config {
    /// configuration for the database.
    #[serde(default)]
    pub db: DbConfig,
    /// filters to apply to incoming changes.
    #[serde(default)]
    pub filter: Filter,
}

/// component for historizing elements & attributes via SQLite.
pub struct History {
    connection: Conn,
    filter: Arc<RwLock<Filter>>,
}
struct NotificationProvider {
    connection: Conn,
    filter: Arc<RwLock<Filter>>,
}
impl base::Component for History {
    const ID: &'static str = "history";
    type Config = Config;
    type ConfigError = rusqlite::Error;

    fn new(config: Self::Config, _handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self {
            connection: Conn::new(config.db)?,
            filter: Arc::new(RwLock::new(config.filter))
        })
    }

    type InitializationError = rusqlite::Error;

    fn init(&mut self, init_handle: InitHandle, _handle: Handle) -> Result<(), Self::InitializationError> {
        init_handle.add_notification_provider(NotificationProvider {
            connection: self.connection.clone(),
            filter: self.filter.clone(),
        });
        self.connection.init_db()
    }

    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError> {
        *self.filter.write() = config.filter;
        self.connection.reconfigure(config.db)
    }
}
impl base::NotificationProvider for NotificationProvider {
    fn notify(&self, notification: Notification) {
        if !self.filter.read().allows(&notification) { return; }
        let now = jiff::Timestamp::now();
        let element_id = notification.element_id;
        let attribute_id = notification.attribute_id;
        let value = notification.change.new_value();
        if let Err(e) = self.connection.add_change(&element_id, &attribute_id, now, value.map(|v| &**v)) {
            error!("error logging attribute change to database: {e}");
        }
    }
}

impl History {
    /// returns the history of a single attribute.
    pub fn attribute_history(&self, element: &str, attribute: &str) -> Result<AttributeHistory, RetrieveHistoryError> {
        self.connection.get_attribute_history(element, attribute)
    }
    /// returns the history of an element.
    pub fn element_history(&self, element: &str) -> Result<ElementHistory, RetrieveHistoryError> {
        self.connection.element_history(element)
    }
    /// returns the entire history.
    pub fn global_history(&self) -> Result<GlobalHistory, RetrieveHistoryError> {
        self.connection.all_histories()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use toml::toml;
    use utilities::filter::{FilterPriority, SingleFilter};
    use utilities::parse_test;
    parse_test!(empty(Config): toml::Table::new() => Config {
        db: DbConfig::default(),
        filter: Filter::default(),
    });
    parse_test!(with_db(Config): toml!{
        db.path = "db.sqlite3"
    } => Config {
        db: DbConfig {
            path: "db.sqlite3".into(),
            ..Default::default()
        },
        filter: Filter::default()
    });
    parse_test!(with_filter(Config): toml!{
        filter.elements.allow = ["foo"]
    } => Config {
        db: DbConfig::default(),
        filter: Filter {
            element: SingleFilter {
                whitelist: vec!["foo".into()],
                blacklist: vec![],
                priority: FilterPriority::default(),
            },
            attributes: SingleFilter::default(),
        }
    });
}
