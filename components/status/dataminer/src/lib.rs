//! Component allowing for the tracking of the status of data-miners.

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

#[allow(unused_imports, reason="is usually used when anything other than `filters` are selected.")]
#[macro_use]
extern crate tracing;

use axum::response::IntoResponse;
use base::{Handle, InitHandle};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use utilities::Status;

const LAST_SEEN_ATTR_ID: &str = "miner.last_seen";

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
/// configuration for a single data-miner.
pub struct MinerConfig {
    /// The duration after which the data-miner times out.
    #[serde(with="utils::duration_parsing", default="utilities::config::times::day")]
    pub timeout: jiff::SignedDuration,
}
impl Default for MinerConfig {
    fn default() -> Self {
        Self {
            timeout: utilities::config::times::day(),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
/// The configuration for the [`DataminerStatus`] component
pub struct Config {
    /// configurations for each data-miner. flattened.
    #[serde(flatten)]
    pub miners: HashMap<Box<str>, MinerConfig>,
}

/// Component providing the status of data-miners.
///
/// Data-miners can ping "/miner/ping?id={id}" to signal that they're online.
#[derive(Debug, Clone)]
pub struct DataminerStatus {
    config: Arc<RwLock<Config>>,
}
type TimeoutChannel = Mutex<Option<tokio::sync::oneshot::Sender<()>>>;

struct RequestHandle {
    handle: Handle,
    config: Arc<RwLock<Config>>,
    timeouts: Arc<tokio::sync::RwLock<HashMap<Box<str>, TimeoutChannel>>>
}
impl base::Component for DataminerStatus {
    const ID: &'static str = "miner";
    type Config = utilities::config::Status<Config>;
    type ConfigError = !;

    fn new(config: Self::Config, _handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self {
            config: Arc::new(RwLock::new(config.status)),
        })
    }

    type InitializationError = !;
    fn init(&mut self, init_handle: InitHandle, handle: Handle) -> Result<(), Self::InitializationError> {
        init_handle.add_request_handler(RequestHandle {
            handle,
            config: self.config.clone(),
            timeouts: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        });
        Ok(())
    }

    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError> {
        *self.config.write() = config.status;
        Ok(())
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct MinerRequest {
    id: Box<str>,
}
#[async_trait::async_trait]
impl base::RequestHandler for RequestHandle {
    fn handles(&self, request: &axum::extract::Request) -> bool {
        matches!(request.uri().path(), "/miner/ping")
    }

    async fn handle(&self, request: axum::extract::Request) -> axum::response::Response {
        use axum::extract::{FromRequest, Query};
        use utilities::ServerExt;

        debug_assert_eq!(request.uri().path(), "/miner/ping");
        let Query(MinerRequest { id }) = match Query::<MinerRequest>::from_request(request, &()).await {
            Ok(v) => v,
            Err(e) => return e.into_response(),
        };
        if let Err(e) = ServerExt::set_attribute(&self.handle, &id, LAST_SEEN_ATTR_ID, jiff::Timestamp::now()) {
            error!("error serializing timestamp for data-miner: {e}");
        }
        trace!("received request from data-miner: {id}");
        self.handle.set_status(&id, Status::Online);

        let timeouts = self.timeouts.read().await;
        if let Some(timeout_channel) = timeouts.get(&*id) {
            let mut channel = timeout_channel.lock().await;
            let (sender, receiver) = tokio::sync::oneshot::channel::<()>();
            if let Some(old) = channel.replace(sender) {
                trace!("notifying old timeout task of ping");
                let _ = old.send(()); // notify previous timeout task of timeout.
            }
            if let Some(timeout) = self.get_timeout(&id) {
                let handle = self.handle.clone();
                tokio::spawn(async move {
                    trace!("waiting for timeout");
                    if tokio::time::timeout(timeout, receiver).await.is_err() {
                        handle.set_status(&id, Status::Offline);
                        debug!("dataminer timed out");
                    }
                });
            }
        } else {
            drop(timeouts);
            if let Some(timeout) = self.get_timeout(&id) {
                let (sender, receiver) = tokio::sync::oneshot::channel::<()>();
                let handle = self.handle.clone();
                self.timeouts.write().await
                    .insert(id.clone(), Mutex::new(Some(sender)));
                tokio::spawn(async move {
                    trace!("waiting for timeout");
                    if tokio::time::timeout(timeout, receiver).await.is_err() {
                        handle.set_status(&id, Status::Offline);
                        debug!("dataminer timed out");
                    }
                });
            }
        }

        axum::response::Response::new(axum::body::Body::empty())
    }
}
impl RequestHandle {
    fn get_timeout(&self, id: &str) -> Option<tokio::time::Duration> {
        let conf = self.config.read();
        conf.miners.get(id)?.timeout.try_into().ok()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use base::Component;
    use toml::toml;
    use utilities::parse_test;
    use utilities::config::Status;
    parse_test!(empty(<DataminerStatus as Component>::Config): toml::Table::new() => error);
    parse_test!(parse(<DataminerStatus as Component>::Config): toml!{
        [status.foo]
        timeout = "100s"
        [status.bar]
        timeout = "6h"
    } => Status {
        status: Config {
            miners: HashMap::from([
                ("foo".into(), MinerConfig { timeout: jiff::SignedDuration::from_secs(100) }),
                ("bar".into(), MinerConfig { timeout: jiff::SignedDuration::from_hours(6) }),
            ])
        }
    });
}
