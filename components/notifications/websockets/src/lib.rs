//! Component providing websockets for my status server.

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

#[cfg(feature = "auth")]
mod auth;

#[allow(unused_imports, reason="is usually used when anything other than `filters` are selected.")]
#[macro_use]
extern crate tracing;



use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use axum::extract::Request;
use futures_util::stream::SplitSink;
use parking_lot::RwLock;
use tokio::sync::{
    Mutex,
    RwLock as AsyncRwLock,
};
use base::{Handle, InitHandle, Notification};
use utilities::filter::Filter;
use axum::extract::ws::{WebSocket as AxumWS, Message};
use axum::response::{IntoResponse, Response};
use futures_util::{SinkExt, StreamExt};

fn default_paths() -> HashSet<String> {
    HashSet::from([
        "/api/ws".to_string(),
        "/api/websocket".to_string(),
        "/api/socket".to_string(),
        "/ws".to_string(),
        "/websocket".to_string(),
        "/socket".to_string(),
    ])
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
/// Configuration for the [`Websockets`]
pub struct Config {
    /// The paths on which to listen for incoming connections.
    #[serde(default="default_paths")]
    pub paths: HashSet<String>,
    /// Filter to apply globally to all connections (unless the user is made into an exception).
    #[serde(default)]
    pub filter: Filter,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            paths: default_paths(),
            filter: Filter::default(),
        }
    }
}


/// Component providing websockets for the status server.
pub struct Websockets {
    paths: Arc<RwLock<HashSet<Box<str>>>>,
    filter: Arc<RwLock<Filter>>,
}
struct Socket {
    ws: Mutex<SplitSink<AxumWS, Message>>,
    connected: AtomicBool,
    #[cfg(feature = "auth")]
    user: RwLock<auth::WebsocketUser>
}
type SocketList = Arc<AsyncRwLock<Vec<Arc<Socket>>>>;
struct NotificationProvider {
    sockets: SocketList,
    filter: Arc<RwLock<Filter>>,
    #[cfg(feature = "api")]
    handle: Handle,
}
struct RequestHandler {
    sockets: SocketList,
    routes: Arc<RwLock<HashSet<Box<str>>>>,
    handle: Handle,
}
impl base::Component for Websockets {
    const ID: &'static str = "sockets";
    type Config = utilities::config::Notification<Config>;
    type ConfigError = !;

    fn new(config: Self::Config, _handle: Handle) -> Result<Self, Self::ConfigError> {
        let config = config.notification;
        Ok(Self {
            paths: Arc::new(RwLock::new(
                config.paths.into_iter()
                    .map(String::into_boxed_str)
                    .collect()
            )),
            filter: Arc::new(RwLock::new(config.filter)),
        })
    }

    type InitializationError = !;

    fn init(&mut self, init_handle: InitHandle, handle: Handle) -> Result<(), Self::InitializationError> {
        let sockets = Arc::new(AsyncRwLock::new(Vec::new()));
        init_handle.add_notification_provider(NotificationProvider {
            sockets: sockets.clone(),
            filter: self.filter.clone(),
            #[cfg(feature="api")]
            handle: handle.clone(),
        });
        init_handle.add_request_handler(RequestHandler {
            sockets: sockets.clone(),
            routes: self.paths.clone(),
            handle,
        });
        tokio::spawn(socket_cleanup(sockets));
        Ok(())
    }

    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError> {
        let paths = config.notification.paths.into_iter()
            .map(String::into_boxed_str)
            .collect();
        *self.paths.write() = paths;
        *self.filter.write() = config.notification.filter;
        Ok(())
    }
}

impl base::NotificationProvider for NotificationProvider {
    fn notify(&self, notification: Notification) {
        use api_types::websocket::Message;

        let sockets = self.sockets.clone();
        let filter = self.filter.clone();
        let mut allowed = filter.read().allows(&notification);

        #[cfg(feature = "api")]
        if let Some(api) = self.handle.get_component::<api::Api>() {
            let filter = api.get_filters();
            allowed &= !filter.elements.allows(&notification.element_id) ||
                !filter.attributes.allows(&*notification.attribute_id);
        }

        let notif = Message::from(notification.clone());
        let bytes = match serde_json::to_string(&notif) {
            Ok(v) => v,
            Err(e) => {
                error!("couldn't serialize notification: {e}");
                return;
            }
        };
        let message = axum::extract::ws::Message::Text(axum::extract::ws::Utf8Bytes::from(bytes));
        trace!("sending {message:?} to websockets");

        tokio::spawn(async move {
            let lock = sockets.read().await;
            for socket in &*lock {
                if !socket.connected.load(Ordering::Relaxed) {
                    continue;
                }
                #[cfg_attr(not(feature = "auth"), expect(unused_mut, reason="this mut is needed with the `auth` feature."))]
                let mut allowed = allowed;
                #[cfg(feature = "auth")]
                {
                    let user = socket.user.read();
                    allowed |= user.allows(&notification);
                }
                if !allowed {
                    continue;
                }
                if let Err(e) = socket.ws.lock().await
                    .send(message.clone()).await {
                    error!("error sending notification to websocket: {e}");
                    socket.connected.store(false, Ordering::Relaxed);
                }
            }
        });
    }
}
#[async_trait::async_trait]
impl base::RequestHandler for RequestHandler {
    fn handles(&self, request: &Request) -> bool {
        let path = request.uri().path();
        self.routes.read().contains(path)
    }
    async fn handle(&self, request: Request) -> Response {
        use axum::extract::ws::WebSocketUpgrade;
        use axum::extract::FromRequest;
        match WebSocketUpgrade::from_request(request, &()).await {
            Ok(upgrade) => {
                let sockets = self.sockets.clone();
                let handle = self.handle.clone();
                upgrade.on_upgrade(move |socket| async move {
                    let (sender, receiver) = socket.split();
                    let socket = Arc::new(Socket {
                        ws: Mutex::new(sender),
                        connected: AtomicBool::new(true),
                        #[cfg(feature = "auth")]
                        user: RwLock::new(auth::WebsocketUser::ANONYMOUS),
                    });
                    sockets.write().await.push(socket.clone());
                    tokio::spawn(handle_downstream(socket, receiver, handle));
                })
            },
            Err(e) => e.into_response(),
        }
    }
}
#[cfg_attr(not(feature = "auth"), expect(clippy::unused_async, reason="this actually becomes async with the `auth` feature."))]
#[cfg_attr(not(feature = "auth"), expect(unused_mut, reason="this actually becomes mut with the `auth` feature."))]
async fn handle_downstream(socket: Arc<Socket>, mut receiver: futures_util::stream::SplitStream<axum::extract::ws::WebSocket>, handle: Handle) {
    #[cfg(not(any(feature = "auth")))]
    let _ = (socket, receiver, handle);
    #[cfg(not(any(feature = "auth")))]
    return; // short path if no incoming messages are expected.


    #[cfg(feature = "auth")]
    use api_types::websocket::UpstreamMessage;
    #[cfg(feature = "auth")]
    while let Some(Ok(msg)) = receiver.next().await {
        match msg {
            Message::Text(txt) => {
                let content: UpstreamMessage = match serde_json::from_str(txt.as_str()) {
                    Ok(v) => v,
                    Err(e) => {
                        error!("received invalid JSON via websocket: {e}");
                        continue;
                    }
                };
                match content {
                    #[cfg(feature = "auth")]
                    UpstreamMessage::Login(session_id) => {
                        let user = auth::WebsocketUser::load(&session_id, &handle);
                        debug!("api-user logged in: {user:?}");
                        *socket.user.write() = user;
                    },
                    #[cfg(not(any(feature="auth")))]
                    msg => {
                        trace!("feature not enabled for message {msg:?}");
                        continue;
                    }
                }
            }
            v => {
                trace!("received invalid WebSocket message: {v:?}");
                continue;
            }
        }
    }
}

async fn socket_cleanup(ws: SocketList) -> ! {
    let mut ticker = tokio::time::interval(std::time::Duration::from_hours(1));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        ticker.tick().await;
        let mut lock = ws.write().await;
        lock.retain(|socket| socket.connected.load(Ordering::Relaxed));
    }
}


#[cfg(test)]
mod test {
    use base::Component;
    use super::*;
    use utilities::parse_test;
    use utilities::filter::{AttributeChange, AttributeEvent, AttributeIdMatcher, FilterPriority, SingleFilter, StateChange};
    use toml::toml;

    parse_test!(empty(<Websockets as Component>::Config): toml::Table::new() => error);
    parse_test!(path(<Websockets as Component>::Config): toml!{
        [notify]
        paths = ["/tmp", "/tmp/ws"]
    } => utilities::config::Notification::new(Config {
        paths: HashSet::from(["/tmp".to_string(), "/tmp/ws".to_string()]),
        filter: Filter::default(),
    }));
    parse_test!(filter(<Websockets as Component>::Config): toml!{
        [notify]
        filter.changes.deny = [ { attribute.id="minecraft.players", attribute.exact=false } ]
    } => utilities::config::Notification::new(Config {
        paths: HashSet::from([
            "/api/ws".to_string(),
            "/api/websocket".to_string(),
            "/api/socket".to_string(),
            "/ws".to_string(),
            "/websocket".to_string(),
            "/socket".to_string(),
        ]),
        filter: Filter {
            element: SingleFilter::default(),
            attributes: SingleFilter {
                whitelist: vec![],
                blacklist: vec![StateChange::AttributeChange(AttributeChange {
                    id: Some(AttributeIdMatcher {
                        id: "minecraft.players".to_string(),
                        exact: false,
                    }),
                    event: AttributeEvent::Any,
                })],
                priority: FilterPriority::Whitelist,
            },
        },
    }));
    parse_test!(full(<Websockets as Component>::Config): toml!{
        [notify]
        paths = ["/tmp", "/tmp/ws"]
        filter.changes.deny = [ { attribute.id="minecraft.players", attribute.exact=false } ]
    } => utilities::config::Notification::new(Config {
        paths: HashSet::from(["/tmp".to_string(), "/tmp/ws".to_string()]),
        filter: Filter {
            element: SingleFilter::default(),
            attributes: SingleFilter {
                whitelist: vec![],
                blacklist: vec![StateChange::AttributeChange(AttributeChange {
                    id: Some(AttributeIdMatcher {
                        id: "minecraft.players".to_string(),
                        exact: false,
                    }),
                    event: AttributeEvent::Any,
                })],
                priority: FilterPriority::Whitelist,
            },
        },
    }));
}