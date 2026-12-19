//! Component providing an API for my status server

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
#[cfg(feature = "auth")]
pub use auth::User;

#[allow(unused_imports, reason="is usually used when anything other than `filters` are selected.")]
#[macro_use]
extern crate tracing;

use std::ops::Deref;
use std::sync::Arc;
use axum::body::Body;
use parking_lot::RwLock;
use base::{Handle, InitHandle};
use utilities::filter::{AttributeIdMatcher, SingleFilter};

fn default_path() -> Box<str> { Box::from("/api/") }


#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
/// Configuration for the Api component
pub struct Config {
    /// The path at which the API lives.
    #[serde(default="default_path")]
    pub path: Box<str>,

    /// Filters applied to which attributes will be returned.
    #[serde(default)]
    #[serde(alias="attribute-filter",
        alias="filter_attribute", alias="filter_attributes", alias="filter-attribute", alias="filter-attributes",
        alias="attribute", alias="attributes")]
    pub attribute_filter: SingleFilter<AttributeIdMatcher>,

    /// Filters applied to which elements will be returned.
    #[serde(default)]
    #[serde(alias="element-filter",
        alias="filter_element", alias="filter_elements", alias="filter-element", alias="filter-elements",
        alias="element", alias="elements")]
    pub element_filter: SingleFilter<Box<str>>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            path: default_path(),
            attribute_filter: SingleFilter::default(),
            element_filter: SingleFilter::default(),
        }
    }
}

/// Filter for the API
pub struct Filters {
    /// Filters whether an attribute is allowed to be shown or not
    pub attribute_filter: SingleFilter<AttributeIdMatcher>,
    /// Filters whether an element is allowed to be shown or not.
    pub element_filter: SingleFilter<Box<str>>,
}

/// Provides an API for interacting with the status server.
///
/// Currently implemented:
/// - [x] current state of all elements
/// - [ ] current state of specific element
/// - [ ] specific attribute of specific element
pub struct Api {
    filters: Arc<RwLock<Filters>>,
    base_route: Arc<RwLock<Box<str>>>,
}
impl Api {
    /// returns a reference to the configured filters
    #[must_use]
    pub fn get_filters(&self) -> impl Deref<Target=Filters> {
        self.filters.read()
    }
}
struct RequestHandler {
    filters: Arc<RwLock<Filters>>,
    route: Arc<RwLock<Box<str>>>,
    handle: Handle,
}
impl base::Component for Api {
    const ID: &'static str = "api";
    type Config = Config;
    type ConfigError = !;

    fn new(config: Self::Config, _handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self {
            filters: Arc::new(RwLock::new(Filters {
                attribute_filter: config.attribute_filter,
                element_filter: config.element_filter,
            })),
            base_route: Arc::new(RwLock::new(config.path)),
        })
    }

    type InitializationError = !;

    fn init(&mut self, init_handle: InitHandle, handle: Handle) -> Result<(), Self::InitializationError> {
        init_handle.add_request_handler(RequestHandler {
            route: self.base_route.clone(),
            filters: self.filters.clone(),
            handle,
        });
        Ok(())
    }

    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError> {
        *self.base_route.write() = config.path;
        *self.filters.write() = Filters {
            attribute_filter: config.attribute_filter,
            element_filter: config.element_filter,
        };
        Ok(())
    }
}
#[async_trait::async_trait]
impl base::RequestHandler for RequestHandler {
    fn handles(&self, request: &axum::extract::Request) -> bool {
        let mut path = request.uri().path().trim_matches('/');
        let route_lock = self.route.read();
        let prefix = route_lock.trim_matches('/');
        if !path.starts_with(prefix) {
            trace!("not a request to the API");
            return false;
        }
        path = &path[prefix.len()..];
        drop(route_lock);
        trace!("got api request to endpoint \"{path}\"");
        matches!(path,
            "" | "/" | "/current"
        ) || (cfg!(feature = "auth") && matches!(path,
            "/login" // TODO: more auth rules
        ))
        // TODO: Auth & history
    }

    async fn handle(&self, request: axum::extract::Request) -> axum::response::Response {
        let path = request.uri().path().trim_matches('/');
        let path = self.trim_prefix(path);
        let (code, json) = match path {
            "" | "/" => handles::index(),
            "/current" => handles::current(request, &self.handle, &self.filters).await,
            #[cfg(feature = "auth")]
            "/login" => handles::login(request, self.handle.clone()).await,
            _ => todo!(),
        };
        axum::response::Response::builder()
            .header("Content-Type", "application/json")
            .header("Access-Control-Allow-Origin", "*")
            .header("Access-Control-Allow-Methods", "GET")
            .header("Access-Control-Allow-Headers", "*")
            .status(code)
            .body(Body::new(json))
            .expect("some argument failed to parse?")
    }
}
impl RequestHandler {
    fn trim_prefix<'a>(&self, path: &'a str) -> &'a str {
        let route_lock = self.route.read();
        let prefix = route_lock.trim_matches('/');
        &path[prefix.len()..]
    }
}

mod handles {
    macro_rules! json {
            ($code:expr, $val:expr) => {
                match ::serde_json::to_string(&$val) {
                    Ok(v) => ($code, v),
                    Err(e) => {
                        error!("couldn't JSON-serialize response: {e}");
                        match ::serde_json::to_string(&::api_types::ApiResponse::<(), ()>::ServerError(::api_types::ServerError {
                            id: "json.serialize".to_string(),
                            message: e.to_string(),
                        })) {
                            Ok(v) => (500, v),
                            Err(e) => {
                                error!("couldn't JSON serialize JSON serialization error?!?!? ({e})");
                                (200, "{}".to_string())
                            }
                        }
                    }
                }
            };
        }
    /// When the request was ok
    macro_rules! ok {
            ($val:expr) => {
                json!(200, ::api_types::ApiResponse::<_, ()>::Ok($val))
            };
        }
    /// User error
    #[allow(unused_macros, reason="will get used later")]
    macro_rules! err {
            ($code:literal, $val:expr) => {
                json!($code, ::api_types::ApiResponse::<(), _>::ClientError($val))
            };
        }
    /// Server-side exception
    #[allow(unused_macros, reason="will get used later")]
    macro_rules! exception {
            ($id:literal, $msg:expr) => {
                json!(500, ::api_types::ApiResponse::<(), ()>::ServerError(::api_types::ServerError {
                    id: $id.to_string(),
                    message: $msg.to_string()
                }))
            };
        }

    use std::collections::HashMap;
    use std::sync::Arc;
    use axum::extract::Request;
    use parking_lot::RwLock;
    use base::Handle;
    use crate::Filters;
    
    pub fn index() -> (u16, String) {
        ok!("Welcome to the API!")
    }

    #[cfg(not(feature = "auth"))]
    pub async fn current(request: Request, state: &Handle, filters: &Arc<RwLock<Filters>>) -> (u16, String) {
        let filters = filters.read();
        ok!(api_types::States(state.all_elements()
            .into_iter()
            .filter(|(id, _)| filters.element_filter.allows(id))
            .map(|(id, state)| {
                (id, api_types::State(state.attribute_value_map()
                    .into_iter()
                    .filter(|(id, _)| filters.attribute_filter.allows(&**id))
                    .map(|(id, val)| (id, (*val).clone()))
                    .collect())
                )
            })
            .collect::<HashMap<_, _>>()
        ))
    }

    #[cfg(feature = "auth")]
    pub async fn current(request: Request, handle: &Handle, filters: &Arc<RwLock<Filters>>) -> (u16, String) {
        use axum::extract::{Json, FromRequest};
        use crate::auth::User;
        let user = match Json::from_request(request, &()).await {
            Ok(Json(api_types::auth::Authentication { session_id })) => User::try_logged_in(&session_id, handle),
            Err(e) => {
                trace!("invalid JSON: {e}");
                User::ANONYMOUS
            }
        };
        let filters = filters.read();
        ok!(api_types::States(handle.all_elements()
            .into_iter()
            .filter(|(id, _)| filters.element_filter.allows(id) || user.allows_element(id))
            .map(|(id, state)| {
                (id, api_types::State(state.attribute_value_map()
                    .into_iter()
                    .filter(|(id, _)| filters.attribute_filter.allows(&**id) || user.allows_attribute(id))
                    .map(|(id, val)| (id, (*val).clone()))
                    .collect())
                )
            })
            .collect::<HashMap<_, _>>()
        ))
    }
    #[cfg(feature = "auth")]
    pub async fn login(request: Request, state: Handle) -> (u16, String) {
        use axum::extract::{FromRequest, Json};
        let Json(api_types::auth::LoginRequest { username, password }): Json<api_types::auth::LoginRequest> = match Json::from_request(request, &()).await {
            Ok(v) => v,
            Err(_e) => return err!(400, "missing username/password"),
        };
        let Some(auth) = state.get_component::<auth::Auth>() else {
            return err!(404, "login is not enabled");
        };
        match auth.try_login(&username, &password) {
            Ok(Some(id)) => ok!(api_types::auth::LoginResponse { session_id: id.to_string() }),
            Ok(None) => err!(401, "invalid username/password"),
            Err(e) => exception!("auth.internal", e),
        }
    }
}


#[cfg(test)]
mod test {
    use toml::toml;
    use utilities::filter::FilterPriority;
    use utilities::parse_test;
    use super::*;

    parse_test!(parse_empty(Config): toml::Table::new() => Config {
        path: "/api/".to_string().into_boxed_str(),
        attribute_filter: SingleFilter::default(),
        element_filter: SingleFilter::default(),
    });
    parse_test!(with_path(Config): toml!{path = "/legacy/api"} => Config {
        path: "/legacy/api".to_string().into_boxed_str(),
        attribute_filter: SingleFilter::default(),
        element_filter: SingleFilter::default(),
    });
    parse_test!(attribute_filter(Config): toml!{attributes.allow = [{ id="test" }, { id="foo.bar", exact=false }]} => Config {
        path: "/api/".to_string().into_boxed_str(),
        attribute_filter: SingleFilter {
            whitelist: vec![
                AttributeIdMatcher { id: "test".to_string(), exact: true },
                AttributeIdMatcher { id: "foo.bar".to_string(), exact: false }
            ],
            blacklist: vec![],
            priority: FilterPriority::default(),
        },
        element_filter: SingleFilter::default(),
    });
    parse_test!(element_filter(Config): toml!{elements.deny = ["foo", "bar"]} => Config {
        path: "/api/".to_string().into_boxed_str(),
        attribute_filter: SingleFilter::default(),
        element_filter: SingleFilter {
            whitelist: vec![],
            blacklist: vec![
                "foo".to_string().into_boxed_str(),
                "bar".to_string().into_boxed_str(),
            ],
            priority: FilterPriority::default(),
        }
    });
}

