use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use bytecode::ByteCode;
use parking_lot::{Mutex, RwLock};
use rusqlite::{Error, OptionalExtension};
use crate::{AttributeHistory, ElementHistory, GlobalHistory, HistoryEntry};

mod defaults {
    use std::path::PathBuf;
    pub fn path() -> PathBuf {
        "history.sqlite3".into()
    }
    pub fn element_lookup_table() -> Box<str> {
        "element".into()
    }
    pub fn attribute_lookup_table() -> Box<str> {
        "attribute".into()
    }
    pub fn attribute_change_table() -> Box<str> {
        "change".into()
    }
}

/// Configuration for the database
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct DbConfig {
    /// The path to the database.
    #[serde(default="defaults::path")]
    pub path: PathBuf,
    /// The lookup table for the elements
    #[serde(default="defaults::element_lookup_table")]
    pub element_lookup_table: Box<str>,
    /// THe lookup table for the attributes
    #[serde(default="defaults::attribute_lookup_table")]
    pub attribute_lookup_table: Box<str>,
    /// The table for the changes
    #[serde(default="defaults::attribute_change_table")]
    #[serde(alias="attribute_changes_table")]
    pub attribute_change_table: Box<str>,
}
impl Default for DbConfig {
    fn default() -> Self {
        Self {
            path: defaults::path(),
            element_lookup_table: defaults::element_lookup_table(),
            attribute_lookup_table: defaults::attribute_lookup_table(),
            attribute_change_table: defaults::attribute_change_table(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Conn {
    connection: Arc<Mutex<rusqlite::Connection>>,
    config: Arc<RwLock<DbConfig>>,
}
impl Conn {
    pub fn new(config: DbConfig) -> Result<Self, Error> {
        Ok(Self {
            connection: Arc::new(Mutex::new(rusqlite::Connection::open(&config.path)?)),
            config: Arc::new(RwLock::new(config)),
        })
    }
    fn conn(&self) -> parking_lot::MutexGuard<'_, rusqlite::Connection> {
        self.connection.lock()
    }
    fn conf(&self) -> parking_lot::RwLockReadGuard<'_, DbConfig> {
        self.config.read()
    }
    pub fn reconfigure(&mut self, conf: DbConfig) -> Result<(), Error> {
        let mut lock = self.config.write();
        if lock.path != conf.path {
            *self.conn() = rusqlite::Connection::open(&conf.path)?;
        }
        *lock = conf;
        self.init_db()
    }
    pub fn init_db(&self) -> Result<(), Error> {
        let conn = self.conn();
        let config = self.conf();
        let DbConfig { path: _, element_lookup_table, attribute_lookup_table, attribute_change_table } = &*config;
        // TODO: change it so that the columns are created if they don't exist.
        conn.execute(&format!("\
CREATE TABLE IF NOT EXISTS {element_lookup_table} (
    id INTEGER NOT NULL CONSTRAINT element_pk PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE
)"), [])?;
        conn.execute(&format!("\
CREATE TABLE IF NOT EXISTS {attribute_lookup_table} (
    id INTEGER NOT NULL CONSTRAINT attribute_pk PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE
)"), [])?;
        conn.execute(&format!("\
CREATE TABLE IF NOT EXISTS {attribute_change_table} (
    id INTEGER NOT NULL CONSTRAINT attribute_change_pk PRIMARY KEY AUTOINCREMENT,
    element_id INTEGER NOT NULL CONSTRAINT attribute_change_element_fk REFERENCES {element_lookup_table},
    attribute_id INTEGER NOT NULL CONSTRAINT attribute_change_attribute_fk REFERENCES {attribute_lookup_table},
    val TEXT,
    timestamp_secs INTEGER,
    timestamp_subsec_nanos INTEGER
)"), [])?;
        Ok(())
    }
    pub fn try_get_element_id(&self, element: &str) -> Result<Option<i64>, Error> {
        let conf = self.conf();
        let element_lookup_table = &conf.element_lookup_table;
        self.conn().query_row(
            &format!("SELECT * FROM {element_lookup_table} WHERE name=$1"),
            [element],
            |row| row.get("id")
        ).optional()
    }
    pub fn get_or_insert_element_id(&self, element: &str) -> Result<i64, Error> {
        let config = self.conf();
        let element_lookup_table = &config.element_lookup_table;
        let conn = self.conn();
        conn.execute(&format!("INSERT INTO {element_lookup_table}(v) VALUES ($1) ON CONFLICT IGNORE"), [element])?;
        conn.query_one(
            &format!("SELECT * FROM {element_lookup_table} WHERE name=$1"),
            [element],
            |row| row.get("id")
        )
    }
    pub fn try_get_attribute_id(&self, attribute: &str) -> Result<Option<i64>, Error> {
        let conf = self.conf();
        let attribute_lookup_table = &conf.attribute_change_table;
        self.conn().query_row(
            &format!("SELECT * FROM {attribute_lookup_table} WHERE name=$1"),
            [attribute],
            |row| row.get("id")
        )
    }
    pub fn get_or_insert_attribute_id(&self, attribute: &str) -> Result<i64, Error> {
        let config = self.conf();
        let attribute_lookup_table = &config.attribute_change_table;
        let conn = self.conn();
        conn.execute(&format!("INSERT INTO {attribute_lookup_table}(v) VALUES ($1) ON CONFLICT IGNORE"), [attribute])?;
        conn.query_one(
            &format!("SELECT * FROM {attribute_lookup_table} WHERE name=$1"),
            [attribute],
            |row| row.get("id")
        )
    }
    pub fn add_change(&self, element: &str, attribute: &str, timestamp: jiff::Timestamp, new_val: Option<&ByteCode>) -> Result<(), Error> {
        let conf = self.conf();
        let attribute_change_table = &conf.attribute_change_table;
        let attribute_id = self.get_or_insert_attribute_id(attribute)?;
        let element_id = self.get_or_insert_element_id(element)?;
        let timestamp_secs = timestamp.as_second();
        let timestamp_subsec_nanos = timestamp.subsec_nanosecond();
        let serialized = new_val.map(|val| serde_json::to_string(val).expect("unable to serialize ByteCode?"));
        self.conn().execute(
            &format!("INSERT INTO {attribute_change_table}(element_id, attribute_id, val, timestamp_secs, timestamp_subsec_nanos VALUES ($1, $2, $3, $4, $5)"),
            (element_id, attribute_id, serialized, timestamp_secs, timestamp_subsec_nanos),
        )?;
        debug!("inserted change into history DB.");
        Ok(())
    }
    pub fn get_attribute_history(&self, element: &str, attribute: &str) -> Result<AttributeHistory, RetrieveHistoryError> {
        let Some(element_id) = self.try_get_element_id(element)? else { return Ok(vec![]) };
        let Some(attribute_id) = self.try_get_attribute_id(attribute)? else { return Ok(vec![]) };
        let conn = self.conn();
        let config = self.conf();
        let table = &config.attribute_change_table;
        let result = conn.prepare(
            &format!("SELECT * FROM {table} WHERE element_id=$1 AND attribute_id=$2;")
        )?.query_map(
            [element_id, attribute_id],
            |row| {
                let value = row.get::<_, Option<String>>("val")?
                    .map(|val: String| serde_json::from_str::<ByteCode>(&val));
                let timestamp_secs: i64 = row.get("timestamp_secs")?;
                let timestamp_subsec_nanos: i32 = row.get("timestamp_subsec_nanos")?;
                let timestamp = jiff::Timestamp::new(timestamp_secs, timestamp_subsec_nanos).unwrap();
                Ok(match value {
                    Some(Ok(v)) => Ok(HistoryEntry {
                        timestamp,
                        value: Some(v),
                    }),
                    None => Ok(HistoryEntry {
                        timestamp,
                        value: None,
                    }),
                    Some(Err(e)) => Err(e)
                })
            }
        )?.collect::<Result<Result<Vec<HistoryEntry>, serde_json::Error>, rusqlite::Error>>();
        Ok(result??)
    }
    pub fn element_history(&self, element: &str) -> Result<ElementHistory, RetrieveHistoryError> {
        let config = self.conf();
        let DbConfig { path: _, element_lookup_table, attribute_lookup_table, attribute_change_table } = &*config;
        let conn = self.conn();
        let results = conn.prepare(
            &format!("\
SELECT {attribute_lookup_table}.name as attribute, val, timestamp_secs, timestamp_subesec_nanos
FROM {element_lookup_table}, {attribute_lookup_table}, {attribute_change_table}
WHERE {element_lookup_table}.id={attribute_change_table}.element_id AND
    {attribute_lookup_table}.id={attribute_change_table}.attribute_id AND
    {element_lookup_table}.name=$1;
")
        )?.query_map([element], |row| {
            let value = row.get::<_, Option<String>>("val")?
                .map(|val: String| serde_json::from_str::<ByteCode>(&val));
            let timestamp_secs: i64 = row.get("timestamp_secs")?;
            let timestamp_subsec_nanos: i32 = row.get("timestamp_subsec_nanos")?;
            let timestamp = jiff::Timestamp::new(timestamp_secs, timestamp_subsec_nanos).unwrap();
            let attribute = row.get::<_,Box<str>>("attribute")?;
            Ok(match value {
                Some(Ok(v)) => Ok((attribute, HistoryEntry {
                    timestamp,
                    value: Some(v),
                })),
                None => Ok((attribute, HistoryEntry {
                    timestamp,
                    value: None,
                })),
                Some(Err(e)) => Err(e)
            })
        })?.collect::<Result<Result<Vec<_>,_>,_>>()??;
        let mut res: ElementHistory = HashMap::new();
        for (attr, val) in results {
            if let Some(list) = res.get_mut(&attr) {
                list.push(val);
            } else {
                res.insert(attr, vec![val]);
            }
        }
        Ok(res)


    }
    pub fn all_histories(&self) -> Result<GlobalHistory, RetrieveHistoryError> {
        let config = self.conf();
        let DbConfig { path: _, element_lookup_table, attribute_lookup_table, attribute_change_table } = &*config;
        let conn = self.conn();
        let results = conn.prepare(
            &format!("\
SELECT {element_lookup_table}.name as element, {attribute_lookup_table}.name as attribute, val, timestamp_secs, timestamp_subesec_nanos
FROM {element_lookup_table}, {attribute_lookup_table}, {attribute_change_table}
WHERE {element_lookup_table}.id={attribute_change_table}.element_id AND
    {attribute_lookup_table}.id={attribute_change_table}.attribute_id;
")
        )?.query_map([], |row| {
            let value = row.get::<_, Option<String>>("val")?
                .map(|val: String| serde_json::from_str::<ByteCode>(&val));
            let timestamp_secs: i64 = row.get("timestamp_secs")?;
            let timestamp_subsec_nanos: i32 = row.get("timestamp_subsec_nanos")?;
            let timestamp = jiff::Timestamp::new(timestamp_secs, timestamp_subsec_nanos).unwrap();
            let element = row.get::<_,Box<str>>("element")?;
            let attribute = row.get::<_,Box<str>>("attribute")?;
            Ok(match value {
                Some(Ok(v)) => Ok((element, attribute, HistoryEntry {
                    timestamp,
                    value: Some(v),
                })),
                None => Ok((element, attribute, HistoryEntry {
                    timestamp,
                    value: None,
                })),
                Some(Err(e)) => Err(e)
            })
        })?.collect::<Result<Result<Vec<_>,_>,_>>()??;
        let mut res: GlobalHistory = HashMap::new();
        for (elem, attr, val) in results {
            if !res.contains_key(&elem) {
                res.insert(elem.clone(), HashMap::new());
            }
            let attr_map = res.get_mut(&elem)
                .unwrap();
            if let Some(list) = attr_map.get_mut(&attr) {
                list.push(val);
            } else {
                attr_map.insert(attr.clone(), vec![val]);
            }
        }
        Ok(res)
    }
}

#[derive(Debug, thiserror::Error)]
/// Errors that can happen while retrieving the history from the database.
pub enum RetrieveHistoryError {
    /// Error in SQLite.
    #[error("sqlite error: {0}")]
    SqliteError(#[from] Error),
    /// An entry contained invalid JSON.
    #[error("corrupted entry: {0}")]
    CorruptedEntry(#[from] serde_json::Error)
}

#[cfg(test)]
mod test {
    use toml::toml;
    use super::*;
    use utilities::parse_test;

    parse_test!(empty(DbConfig): toml::Table::new() => DbConfig {
        path: defaults::path(),
        element_lookup_table: defaults::element_lookup_table(),
        attribute_lookup_table: defaults::attribute_lookup_table(),
        attribute_change_table: defaults::attribute_change_table(),
    });
    parse_test!(with_path(DbConfig): toml!{
        path = "db.sqlite3"
    } => DbConfig {
        path: "db.sqlite3".into(),
        element_lookup_table: defaults::element_lookup_table(),
        attribute_lookup_table: defaults::attribute_lookup_table(),
        attribute_change_table: defaults::attribute_change_table(),
    });
    parse_test!(full_db_config(DbConfig): toml!{
        element_lookup_table = "element"
        attribute_lookup_table = "attribute"
        attribute_changes_table = "attribute-change"
    } => DbConfig {
        path: defaults::path(),
        element_lookup_table: "element".into(),
        attribute_lookup_table: "attribute".into(),
        attribute_change_table: "attribute-change".into(),
    });
    parse_test!(full(DbConfig): toml!{
        path = "db.sqlite3"
        element_lookup_table = "element"
        attribute_lookup_table = "attribute"
        attribute_changes_table = "attribute-change"
    } => DbConfig {
        path: "db.sqlite3".into(),
        element_lookup_table: "element".into(),
        attribute_lookup_table: "attribute".into(),
        attribute_change_table: "attribute-change".into(),
    });
}
