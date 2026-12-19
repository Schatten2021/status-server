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
mod conf;

#[cfg(feature = "auth")]
pub use auth::User;

#[macro_use]
extern crate tracing;

use std::ops::Deref;
use std::sync::Arc;
use axum::body::Body;
use parking_lot::RwLock;
use base::{Handle, InitHandle};

pub use conf::{ApiFilter, Config};
/// Provides an API for interacting with the status server.
///
/// Currently implemented:
/// - [x] current state of all elements
/// - [ ] current state of specific element
/// - [ ] specific attribute of specific element
pub struct Api {
    filters: Arc<RwLock<ApiFilter>>,
    base_route: Arc<RwLock<Box<str>>>,
}
impl Api {
    /// returns a reference to the configured filters
    #[must_use]
    pub fn get_filters(&self) -> impl Deref<Target=ApiFilter> {
        self.filters.read()
    }
}
struct RequestHandler {
    filters: Arc<RwLock<ApiFilter>>,
    route: Arc<RwLock<Box<str>>>,
    handle: Handle,
}
impl base::Component for Api {
    const ID: &'static str = "api";
    type Config = Config;
    type ConfigError = !;

    fn new(config: Self::Config, _handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self {
            filters: Arc::new(RwLock::new(config.filter)),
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
        *self.filters.write() = config.filter;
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
        )) || (cfg!(feature = "history") && matches!(path,
            "/history/attribute" | "/history/element" | "/history"
        ))
    }

    async fn handle(&self, request: axum::extract::Request) -> axum::response::Response {
        let path = request.uri().path().trim_matches('/');
        let path = self.trim_prefix(path);
        let (code, json) = match path {
            "" | "/" => handles::index(),
            "/current" => handles::current(request, &self.handle, &self.filters).await,
            #[cfg(feature = "auth")]
            "/login" => handles::login(request, self.handle.clone()).await,
            #[cfg(feature = "history")]
            "/history" => handles::history::all(request, &self.handle, &self.filters).await,
            #[cfg(feature = "history")]
            "/history/element" => handles::history::element(request, &self.handle, &self.filters).await,
            #[cfg(feature = "history")]
            "/history/attribute" => handles::history::attribute(request, &self.handle, &self.filters).await,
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
        path[prefix.len()..].trim_suffix('/')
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
    use bytecode::ByteCode;
    use parking_lot::RwLock;
    use base::Handle;
    use crate::ApiFilter;
    
    pub fn index() -> (u16, String) {
        ok!("Welcome to the API!")
    }

    // #[cfg(not(feature = "auth"))]
    // #[expect(clippy::unused_async, reason="the alternative version is async.")]
    // pub async fn current(request: Request, state: &Handle, filters: &Arc<RwLock<ApiFilter>>) -> (u16, String) {
    //     let filters = filters.read();
    //     ok!(api_types::States(state.all_elements()
    //         .into_iter()
    //         .filter(|(id, _)| filters.elements.allows(id))
    //         .map(|(id, state)| {
    //             (id, api_types::State(state.attribute_value_map()
    //                 .into_iter()
    //                 .filter(|(id, _)| filters.attributes.allows(&**id))
    //                 .map(|(id, val)| (id, (*val).clone()))
    //                 .collect())
    //             )
    //         })
    //         .collect::<HashMap<_, _>>()
    //     ))
    // }

    // #[cfg(feature = "auth")]
    #[cfg_attr(not(feature="auth"), expect(clippy::unused_async, reason="with auth this becomes async."))]
    pub async fn current(request: Request, handle: &Handle, filters: &Arc<RwLock<ApiFilter>>) -> (u16, String) {
        #[cfg(not(feature = "auth"))]
        let _ = request;
        #[cfg(feature = "auth")]
        use axum::extract::{Json, FromRequest};
        #[cfg(feature = "auth")]
        use crate::auth::User;
        #[cfg(feature = "auth")]
        let user = match Json::from_request(request, &()).await {
            Ok(Json(api_types::auth::Authentication { session_id })) => User::load_from_session(&session_id, handle),
            Err(e) => {
                trace!("invalid JSON: {e}");
                User::ANONYMOUS
            }
        };
        let filters = filters.read();

        #[cfg(not(feature = "auth"))]
        let elem_filter = |(id, _): &(Box<str>, Arc<base::Element>)| filters.elements.allows(id);
        #[cfg(feature = "auth")]
        let elem_filter = |(id, _): &(Box<str>, Arc<base::Element>)| filters.elements.allows(id) ||
            user.filter.elements.allows(id);

        #[cfg(not(feature = "auth"))]
        let attr_filter = |(id, _): &(Box<str>, Arc<ByteCode>)| filters.attributes.allows(&**id);
        #[cfg(feature = "auth")]
        let attr_filter = |(id, _): &(Box<str>, Arc<ByteCode>)| filters.attributes.allows(&**id) ||
            user.filter.elements.allows(&**id);

        ok!(api_types::States(handle.all_elements()
            .into_iter()
            .filter(elem_filter)
            .map(|(id, state)| {
                (id, api_types::State(state.attribute_value_map()
                    .into_iter()
                    .filter(attr_filter)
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

    #[cfg(feature = "history")]
    pub(crate) mod history {
        use std::collections::HashMap;
        use std::sync::Arc;
        use axum::extract::{FromRequest, Request};
        use axum::Json;
        use parking_lot::RwLock;
        use api_types::history::{AttributeHistory, AttributeHistoryElement, ElementHistory, GlobalHistory};
        use base::Handle;
        use history::HistoryEntry;
        use crate::ApiFilter;
        #[cfg(feature = "auth")]
        use crate::User;

        fn convert_attr_history((id, val): (Box<str>, history::AttributeHistory)) -> (Box<str>, AttributeHistory) {
            (id, AttributeHistory(val.into_iter()
                .map(|HistoryEntry { timestamp, value }| AttributeHistoryElement { timestamp, new_value: value })
                .collect()))
        }

        #[cfg_attr(not(feature = "auth"), expect(clippy::unused_async, reason="this becomes async with the `auth` feature."))]
        pub async fn all(request: Request, handle: &Handle, filters: &Arc<RwLock<ApiFilter>>) -> (u16, String) {
            #[cfg(not(feature = "auth"))]
            let _ = request;
            #[cfg(feature = "auth")]
            let user = match Json::from_request(request, &()).await {
                Ok(Json(api_types::auth::Authentication { session_id })) => User::load_from_session(&session_id, handle),
                Err(e) => {
                    trace!("invalid JSON: {e}");
                    User::ANONYMOUS
                }
            };
            let Some(history) = handle.get_component::<history::History>() else {
                return err!(404, "history not enabled");
            };
            let history = match history.global_history() {
                Ok(v) => v,
                Err(e) => {
                    error!("error retrieving history: {e}");
                    return exception!("history.internal", e);
                }
            };
            let filters = filters.read();

            #[cfg(not(feature = "auth"))]
            let elem_filter = |(id, _): &(Box<str>, history::ElementHistory)| filters.elements.allows(&**id);
            #[cfg(feature = "auth")]
            let elem_filter = |(id, _): &(Box<str>, history::ElementHistory)| filters.elements.allows(id) ||
                user.filter.elements.allows(id);

            #[cfg(not(feature = "auth"))]
            let attr_filter = |(id, _): &(Box<str>, history::AttributeHistory)| filters.attributes.allows(&**id);
            #[cfg(feature = "auth")]
            let attr_filter = |(id, _): &(Box<str>, history::AttributeHistory)| filters.attributes.allows(&**id) ||
                user.filter.elements.allows(&**id);
            let val = GlobalHistory(history.into_iter()
                .filter(elem_filter)
                .map(|(element_id, element)| (element_id, ElementHistory(element.into_iter()
                    .filter(attr_filter)
                    .map(convert_attr_history)
                    .collect())))
                .collect());
            ok!(val)
        }
        pub async fn element(request: Request, handle: &Handle, filters: &Arc<RwLock<ApiFilter>>) -> (u16, String) {
            let Json(api_types::history::ElementHistoryRequest { element_id, session_id }) = match Json::from_request(request, &()).await {
                Ok(v) => v,
                Err(e) => {
                    trace!("invalid requst: {e}");
                    return err!(400, "invalid json.")
                },
            };
            #[cfg(not(feature = "auth"))]
            let _ = session_id;
            #[cfg(feature = "auth")]
            let user = session_id.map_or_default(|id| User::load_from_session(&id, handle));

            let filters = filters.read();
            let Some(history) = handle.get_component::<history::History>() else {
                return err!(404, "history not enabled");
            };
            #[cfg(not(feature = "auth"))]
            let is_allowed = filters.elements.allows(&*element_id);
            #[cfg(feature = "auth")]
            let is_allowed = filters.elements.allows(&*element_id) ||
                user.allows_element(&element_id);
            if !is_allowed { return ok!(ElementHistory(HashMap::new())) }
            let history = match history.element_history(&element_id) {
                Ok(v) => v,
                Err(e) => {
                    error!("error retrieving history for element: {e}");
                    return exception!("history.internal", e)
                }
            };
            #[cfg(not(feature = "auth"))]
            let attribute_filter = |(attr_id, _): &(Box<str>, _)| filters.attributes.allows(&**attr_id);
            #[cfg(feature = "auth")]
            let attribute_filter = |(attr_id, _): &(Box<str>, _)| filters.attributes.allows(&**attr_id) ||
                user.allows_attribute(attr_id);
            let val = history.into_iter()
                .filter(attribute_filter)
                .map(convert_attr_history)
                .collect();
            ok!(ElementHistory(val))
        }
        pub async fn attribute(request: Request, handle: &Handle, filters: &Arc<RwLock<ApiFilter>>) -> (u16, String) {
            let Json(api_types::history::AttributeHistoryRequest { element_id, attribute_id, session_id }) = match Json::from_request(request, &()).await {
                Ok(v) => v,
                Err(e) => {
                    trace!("invalid requst: {e}");
                    return err!(400, "invalid json.")
                },
            };
            #[cfg(not(feature = "auth"))]
            let _ = session_id;
            #[cfg(feature = "auth")]
            let user = session_id.map_or_default(|id| User::load_from_session(&id, handle));

            let filters = filters.read();
            let Some(history) = handle.get_component::<history::History>() else {
                return err!(404, "history not enabled");
            };
            #[cfg(not(feature = "auth"))]
            let is_allowed = filters.elements.allows(&*element_id) &&
                filters.attributes.allows(&*attribute_id);
            #[cfg(feature = "auth")]
            let is_allowed = (
                filters.elements.allows(&*element_id) ||
                    user.allows_element(&element_id)
            ) && (
                filters.elements.allows(&*attribute_id) ||
                    user.allows_attribute(&attribute_id)
            );
            if !is_allowed { return ok!(ElementHistory(HashMap::new())) }
            let history = match history.attribute_history(&element_id, &attribute_id) {
                Ok(v) => v,
                Err(e) => {
                    error!("error retrieving history for element: {e}");
                    return exception!("history.internal", e)
                }
            };
            let val = AttributeHistory(history.into_iter()
                .map(|HistoryEntry { timestamp, value }| AttributeHistoryElement { timestamp, new_value: value })
                .collect());
            ok!(val)
        }
    }
}


#[cfg(test)]
mod test {
    use toml::toml;
    use utilities::filter::FilterPriority;
    use utilities::parse_test;
    use utilities::filter::{SingleFilter, AttributeIdMatcher};
    use super::*;

    parse_test!(parse_empty(Config): toml::Table::new() => Config {
        path: "/api/".to_string().into_boxed_str(),
        filter: ApiFilter {
            attributes: SingleFilter::default(),
            elements: SingleFilter::default(),
        }
    });
    parse_test!(with_path(Config): toml!{path = "/legacy/api"} => Config {
        path: "/legacy/api".to_string().into_boxed_str(),
        filter: ApiFilter {
            attributes: SingleFilter::default(),
            elements: SingleFilter::default(),
        }
    });
    parse_test!(attribute_filter(Config): toml!{attributes.allow = [{ id="test" }, { id="foo.bar", exact=false }]} => Config {
        path: "/api/".to_string().into_boxed_str(),
        filter: ApiFilter {
            attributes: SingleFilter {
                whitelist: vec![
                    AttributeIdMatcher { id: "test".to_string(), exact: true },
                    AttributeIdMatcher { id: "foo.bar".to_string(), exact: false }
                ],
                blacklist: vec![],
                priority: FilterPriority::default(),
            },
            elements: SingleFilter::default(),
        }
    });
    parse_test!(element_filter(Config): toml!{elements.deny = ["foo", "bar"]} => Config {
        path: "/api/".to_string().into_boxed_str(),
        filter: ApiFilter {
            attributes: SingleFilter::default(),
            elements: SingleFilter {
                whitelist: vec![],
                blacklist: vec![
                    "foo".to_string().into_boxed_str(),
                    "bar".to_string().into_boxed_str(),
                ],
                priority: FilterPriority::default(),
            }
        }
    });
}

