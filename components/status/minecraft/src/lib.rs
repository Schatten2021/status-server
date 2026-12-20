//! Component allowing for the tracking of the status of minecraft servers.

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
use base::{Component, Handle, InitHandle};
use tokio::time::MissedTickBehavior;
use utilities::{ServerExt, Status};

pub mod attribute_ids {
    //! The ids for the attributes that the component sets.

    /// When the server was last seen
    pub const LAST_SEEN: &str = "minecraft.last_seen";
    /// The version the server is running on.
    pub const VERSION: &str = "minecraft.version";
    /// The protocol version that the server currently runs on.
    pub const PROTOCOL_VERSION: &str = "minecraft.protocol.version";
    /// Parent attribute for all statistics on players (max, online sample).
    pub const PLAYERS: &str = "minecraft.players";
    /// The configured maximum number of players for this server.
    pub const MAX_PLAYERS: &str = "minecraft.players.max";
    /// The amount of players currently online.
    pub const ONLINE_PLAYERS: &str = "minecraft.players.online";
    /// An excerpt from the list of players that are currently online.
    pub const PLAYER_SAMPLE: &str = "minecraft.players.sample";
    /// The description of the server.
    pub const DESCRIPTION: &str = "minecraft.description";
    /// The icon that the server is displayed with.
    pub const FAVICON: &str = "minecraft.favicon";
    /// Whether the server enforces secure chat.
    pub const ENFORCES_SECURE_CHAT: &str = "minecraft.chat.enforces_secure_chat";
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
/// Main config struct.
///
/// Separates the [`JavaConfig`] from a potential bedrock config.
pub struct Config {
    /// The configuration for the java servers.
    pub java: HashMap<Box<str>, JavaConfig>,
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
/// Configuration for a single Minecraft Java server to be checked.
pub struct JavaConfig {
    /// The url of the server to check.
    pub url: Box<str>,
    /// The port of the server.
    /// Defaults to 25565 (the default server port).
    #[serde(default="java_default_port")]
    pub port: u16,
    /// The interval in which to ping the server.
    /// Defaults to once every hour.
    ///
    /// For more information on the format see [`utils::duration_parsing`]
    #[serde(default="hourly")]
    #[serde(with="utils::duration_parsing")]
    pub interval: jiff::SignedDuration,
}

impl Default for JavaConfig {
    fn default() -> Self {
        Self {
            url: Box::from("example.com"),
            port: java_default_port(),
            interval: hourly(),
        }
    }
}

const fn java_default_port() -> u16 {
    25565
}
const fn hourly() -> jiff::SignedDuration {
    jiff::SignedDuration::from_hours(1)
}


/// [`Component`] to allow keeping track of minecraft servers.
///
/// For the attributes it sets, see [`attribute_ids`].
pub struct MinecraftStatus {
    config: Config,
    task_handles: HashMap<Box<str>, tokio::task::JoinHandle<()>>,
    handle: Handle,
}
impl Component for MinecraftStatus {
    const ID: &'static str = "minecraft";
    type Config = utilities::config::Status<Config>;
    type ConfigError = !;

    fn new(config: Self::Config, handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self {
            task_handles: HashMap::new(),
            config: config.status,
            handle,
        })
    }

    type InitializationError = !;

    fn init(&mut self, _init_handle: InitHandle, _handle: base::Handle) -> Result<(), Self::InitializationError> {
        self.task_handles = self.config.java.iter()
            .map(|(a, b)| (a.clone(), b.clone()))
            .map(|(id, conf)| (id.clone(), start_ping(id, conf, self.handle.clone())))
            .collect();
        Ok(())
    }

    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError> {
        let config = config.status;
        // JAVA
        for id in self.config.java.keys()
            .filter(|k| !config.java.contains_key(*k))
            .cloned()
            .collect::<Vec<_>>() {
            if let Some(old) = self.task_handles.remove(&id) {
                old.abort();
            }
            self.config.java.remove(&id);
        }
        for (id, new_config) in config.java.into_iter()
            .filter(|(id, new_conf)| self.config.java.get(id) == Some(new_conf))
            .collect::<Vec<_>>()
        {
            self.config.java.insert(id.clone(), new_config.clone());
            if let Some(old) = self.task_handles.insert(id.clone(), start_ping(id, new_config, self.handle.clone())) {
                old.abort();
            }
        }
        Ok(())
    }
}
impl Drop for MinecraftStatus {
    fn drop(&mut self) {
        self.task_handles.values()
            .for_each(tokio::task::JoinHandle::abort);
    }
}
fn start_ping(id: Box<str>, conf: JavaConfig, state: Handle) -> tokio::task::JoinHandle<()> {
    let mut ticker = tokio::time::interval(conf.interval.try_into().expect("unable to convert to std time"));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);

    tokio::spawn(async move {
        loop {
            ticker.tick().await;

            let response = send_ping(&conf.url, conf.port);
            let Ok(response) = response else {
                state.set_status(&id, Status::Offline);
                continue;
            };
            state.set_status(&id, Status::Online);
            macro_rules! set_attr {
                ($attr:ident, $value:expr) => {
                    if let Err(e) = ::utilities::ServerExt::set_attribute(&state, &id, attribute_ids::$attr, $value) {
                        error!("error setting {} for {}: {}", attribute_ids::$attr, id, e);
                    }
                };
            }
            macro_rules! delete_attr {
                ($attr:ident) => {
                    state.delete_attribute(&id, attribute_ids::$attr, false)
                };
                (recursive $attr:ident) => {
                    state.delete_attribute(&id, attribute_ids::$attr, true)
                };
            }
            macro_rules! opt_attr {
                ($attr_id:ident, $value:expr) => {
                    if let Some(val) = $value {
                        set_attr!($attr_id, val);
                    } else {
                        delete_attr!($attr_id);
                    }
                };
            }
            set_attr!(LAST_SEEN, jiff::Timestamp::now());
            set_attr!(VERSION, response.version.name);
            set_attr!(PROTOCOL_VERSION, response.version.protocol);
            if let Some(players) = response.players {
                set_attr!(MAX_PLAYERS, players.max);
                set_attr!(ONLINE_PLAYERS, players.online);
                if let Some(sample) = players.sample {
                    set_attr!(PLAYER_SAMPLE, sample.into_iter()
                        .map(|p| p.name)
                        .collect::<Vec<_>>()
                    );
                } else {
                    delete_attr!(ONLINE_PLAYERS);
                }
            } else {
                delete_attr!(recursive PLAYERS);
            }
            opt_attr!(DESCRIPTION, response.description);
            opt_attr!(FAVICON, response.favicon);
            opt_attr!(ENFORCES_SECURE_CHAT, response.enforcesSecureChat);
        }
    })
}

fn send_ping(url: &str, port: u16) -> Result<StatusResponse, ()> {
    let mut conn = std::net::TcpStream::connect((url, port))
        .map_err(|e| error!("failed to connect to Minecraft server: {e}"))?;
    minecraft_net::send_packet(
        &mut conn,
        &minecraft_net::packets::handshake::upstream::Handshake::new(minecraft_net::VarInt(776), url.to_string(), port, minecraft_net::VarInt(1)),
        None
    ).map_err(|e| error!("failed to send Handshake to Minecraft server: {e:?}"))?;
    minecraft_net::send_packet(
        &mut conn,
        &minecraft_net::packets::status::upstream::StatusRequest::new(),
        None,
    ).map_err(|e| error!("failed to request status to Minecraft server: {e:?}"))?;
    let response = minecraft_net::read_packet::<_, minecraft_net::packets::status::downstream::StatusResponse>(conn, false)
        .map_err(|e| error!("failed to read status response from Minecraft server: {e:?}"))?;
    trace!("received Minecraft server status response: \"{}\"", response.status);
    serde_json::from_str::<StatusResponse>(&response.status)
        .map_err(|e| error!("received invalid JSON from minecraft server: {e}"))
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[allow(non_snake_case, reason="this a JSON struct that I don't control.")]
struct StatusResponse {
    version: StatusResponseVersion,
    players: Option<StatusResponsePlayers>,
    description: Option<String>,
    favicon: Option<String>,
    enforcesSecureChat: Option<bool>,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct StatusResponseVersion {
    name: String,
    protocol: u16,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct StatusResponsePlayers {
    max: usize,
    online: usize,
    sample: Option<Vec<StatusResponsePlayerSample>>
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct StatusResponsePlayerSample {
    name: String,
    id: String,
}

#[cfg(test)]
mod test {
    use utilities::config::Status;
    use super::*;
    use utilities::parse_test;
    use toml::toml;

    parse_test!(empty(<MinecraftStatus as Component>::Config): toml::Table::new() => error);
    parse_test!(parse(<MinecraftStatus as Component>::Config): toml!{
        [status.java.foo]
        url = "foo.example"

        [status.java.bar]
        url = "bar.example"
        port = 42
        interval = "5h"

    } => Status::new(Config {
        java: HashMap::from([
            (Box::from("foo"), JavaConfig {
                url: Box::from("foo.example"),
                port: java_default_port(),
                interval: hourly(),
            }),
            (Box::from("bar"), JavaConfig {
                url: Box::from("bar.example"),
                port: 42,
                interval: jiff::SignedDuration::from_hours(5)
            })
        ])
    }));
}