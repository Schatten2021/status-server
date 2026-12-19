//! Component for keeping track of the status of websites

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

use std::collections::HashMap;
use base::{Handle, InitHandle};
use utilities::{
    config,
    ServerExt,
    filter::SingleFilter
};
use tokio::time::MissedTickBehavior;

/// The id of the attribute specifying when the website was last seen online.
pub const LAST_SEEN_ID: &str = "website.last_seen";


const fn hourly() -> jiff::SignedDuration {
    jiff::SignedDuration::from_hours(1)
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
/// The configuration for a single website.
pub struct Config {
    /// The url to be pinged.
    /// Requires "http(s)://" prefix.
    pub url: String,

    /// The interval in which to ping the website.
    /// Defaults to once every hour.
    ///
    /// For more info on the format see [`utils::duration_parsing`]
    #[serde(default="hourly")]
    #[serde(with="utils::duration_parsing")]
    pub interval: jiff::SignedDuration,
    /// The status to accept/reject.
    ///
    /// # Note
    /// This always prioritizes the whitelist over the blacklist.
    /// It also always accepts any "Ok"ish (200-299) unless the status is in the blacklist and
    /// rejects any other status.
    #[serde(default)]
    pub status: SingleFilter<u16>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            url: "https://example.com".to_string(),
            interval: hourly(),
            status: SingleFilter::default(),
        }
    }
}
/// Component for keeping track of the status of websites.
pub struct WebsiteStatus {
    config: HashMap<String, Config>,
    task_handles: HashMap<String, tokio::task::JoinHandle<()>>,
    state: Handle,
}
impl base::Component for WebsiteStatus {
    const ID: &'static str = "website";
    type Config = config::Status<HashMap<String, Config>>;
    type ConfigError = !;

    fn new(config: Self::Config, handle: Handle) -> Result<Self, Self::ConfigError> {
        let config = config.status;
        Ok(Self {
            task_handles: HashMap::new(),
            config,
            state: handle,
        })
    }

    type InitializationError = !;
    fn init(&mut self, _init_handle: InitHandle, _handle: base::Handle) -> Result<(), Self::InitializationError> {
        self.task_handles = self.config.iter()
            .map(|(a, b)| (a.clone(), b.clone()))
            .map(|(id, config)| {
                let handle = self.state.clone();
                (id.clone(), spawn_listen_task(id, config, handle))
            }).collect();
        Ok(())
    }

    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError> {
        let config = config.status;
        for id in self.config.keys()
            .filter(|k| !config.contains_key(*k))
            .cloned()
            .collect::<Vec<_>>() {
            if let Some(old) = self.task_handles.remove(&id) {
                old.abort();
            }
            self.config.remove(&id);
        }
        for (id, new_config) in config.into_iter()
            .filter(|(id, new_conf)| self.config.get(id) != Some(new_conf))
            .collect::<Vec<_>>()
        {
            let handle = self.state.clone();
            self.config.insert(id.clone(), new_config.clone());
            if let Some(old) = self.task_handles.insert(id.clone(), spawn_listen_task(id, new_config, handle)) {
                old.abort();
            }
        }
        Ok(())
    }
}
impl Drop for WebsiteStatus {
    fn drop(&mut self) {
        self.task_handles.values()
            .for_each(tokio::task::JoinHandle::abort);
    }
}

fn spawn_listen_task(id: String, config: Config, state: Handle) -> tokio::task::JoinHandle<()> {
    let interval = std::time::Duration::try_from(config.interval)
        .expect("unable to convert jiff duration to std duration");
    let mut ticker = tokio::time::interval(interval);
    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
    tokio::task::spawn(async move {
        let client = reqwest::Client::new();
        loop {
            ticker.tick().await;
            let new_status = matches!(request_website(&client, &config).await, Ok(true));
            state.set_status(&id, new_status.into());
            if new_status {
                use utilities::ServerExt;
                trace!("successfully requested {}", config.url);
                if let Err(e) = ServerExt::set_attribute(&state, &id, LAST_SEEN_ID, jiff::Timestamp::now()) {
                    error!("couldn't set last_seen: Serialization Error: {e}");
                }
            } else {
                trace!("failed to request {}", config.url);
            }
        }
    })
}
async fn request_website(client: &reqwest::Client, config: &Config) -> Result<bool, ()> {
    let status = client.get(&config.url)
        .send().await.map_err(|e| {
        error!("couldn't request {:?}: {e}", config.url);
    })?
        .status();
    Ok(config.status.whitelisted(&status.as_u16()) || status.is_success() && !config.status.blacklisted(&status.as_u16()))
}
#[cfg(test)]
mod test {
    use base::Component;
    use utilities::filter::FilterPriority;
    use utilities::parse_test;
    use super::*;
    use toml::toml;

    parse_test!(empty(<WebsiteStatus as Component>::Config): toml::Table::new() => error);
    parse_test!(parse(<WebsiteStatus as Component>::Config): toml!{
        [status.foo]
        url = "foo.example.com"

        [status.bar]
        url = "bar.example.com"
        interval = "5h10m"
        status.accept = [401]
        status.default = "deny"
    } => config::Status::new(HashMap::from([
        ("foo".to_string(), Config {
            url: "foo.example.com".to_string(),
            interval: hourly(),
            status: SingleFilter::default(),
        }),
        ("bar".to_string(), Config {
            url: "bar.example.com".to_string(),
            interval: jiff::SignedDuration::from_hours(5) + jiff::SignedDuration::from_mins(10),
            status: SingleFilter {
                whitelist: vec![401],
                blacklist: vec![],
                priority: FilterPriority::Blacklist,
            }
        })
    ])));
}
