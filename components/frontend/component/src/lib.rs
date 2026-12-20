//! Component providing the Web Frontend for my status-server.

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

use base::{Component, Handle, InitHandle};

/// frontend component for my status server.
pub struct Frontend;
impl Component for Frontend {
    const ID: &'static str = "frontend";
    type Config = ();
    type ConfigError = !;

    fn new((): Self::Config, _handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self)
    }
    type InitializationError = MissingDependency;

    fn init(&mut self, init_handle: InitHandle, _handle: Handle) -> Result<(), Self::InitializationError> {
        if init_handle.add_dependency::<api::Api>().is_err() { return Err(MissingDependency::Api) }
        if init_handle.add_dependency::<websockets::Websockets>().is_err() { return Err(MissingDependency::Websockets) }
        init_handle.add_request_handler(RequestHandler);
        Ok(())
    }

    fn reconfigure(&mut self, (): Self::Config) -> Result<(), Self::ConfigError> {
        Ok(())
    }
}
/// Returned when a dependency is missing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, thiserror::Error)]
pub enum MissingDependency {
    /// The api couldn't be added as a dependency.
    #[error("Missing API dependency")]
    Api,
    /// The websockets couldn't be added as a dependency.
    #[error("Missing websockets dependency")]
    Websockets,
}

struct RequestHandler;
#[async_trait::async_trait]
impl base::RequestHandler for RequestHandler {
    fn handles(&self, request: &axum::extract::Request) -> bool {
        matches!(request.uri().path(),
            "/" | "" |
            "/static/style.css" |
            "/static/wasm/frontend.js" |
            "/static/wasm/frontend_bg.wasm"
        )
    }

    async fn handle(&self, request: axum::extract::Request) -> axum::response::Response {
        #[cfg(debug_assertions)]
        macro_rules! include_file {
            ($dyn_path:literal | $include_path:literal) => {
                std::fs::read($dyn_path)
                    .map(|data| {
                        ::axum::body::Bytes::from_owner(data)
                    })
                    .unwrap_or_else(|e| {
                        error!(concat!("couldn't read \"", $dyn_path, "\": {}"), e);
                        ::axum::body::Bytes::from_static(include_bytes!($include_path))
                    })
            };
        }
        #[cfg(not(debug_assertions))]
        macro_rules! include_file {
            ($dyn_path:literal | $include_path:literal) => {
                ::axum::body::Bytes::from_static(include_bytes!($include_path))
            };
        }
        let (content, ty) = match request.uri().path() {
            "/" | "" => (include_file!("components/frontend/static/index.html" | "../../static/index.html"), "text/html; charset=utf-8"),
            "/static/style.css" => (include_file!("components/frontend/static/style.css" | "../../static/style.css"), "text/css; charset=utf-8"),
            "/static/wasm/frontend.js" => (include_file!("components/frontend/static/wasm/frontend.js" | "../../static/wasm/frontend.js"), "text/javascript; charset=utf-8"),
            "/static/wasm/frontend_bg.wasm" => (include_file!("components/frontend/static/wasm/frontend_bg.wasm" | "../../static/wasm/frontend_bg.wasm"), "application/wasm"),
            &_ => panic!("unhandled route"),
        };
        axum::response::Response::builder()
            .status(200)
            .header("Content-Type", ty)
            .body(content.into()).unwrap()
    }
}
