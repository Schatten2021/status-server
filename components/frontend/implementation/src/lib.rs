//! Frontend implementation for my status server using [yew.rs](https://yew.rs)
#![warn(clippy::pedantic)]
#![warn(clippy::complexity, clippy::suspicious, clippy::perf, clippy::style, clippy::allow_attributes_without_reason)]
#![allow(
    clippy::needless_continue,
    reason = "adding a `continue` often makes the code easier to read."
)]
#![allow(
    clippy::missing_errors_doc, 
    clippy::doc_markdown,
    clippy::missing_panics_doc,
    reason = "don't want these lints."
)]
#![cfg_attr(not(debug_assertions), deny(clippy::undocumented_unsafe_blocks))]
#![cfg_attr(debug_assertions, warn(clippy::undocumented_unsafe_blocks))]

mod global;
mod state;
mod element_display;
mod attribute_display;
mod login_prompt;

#[macro_use]
extern crate tracing;

use crate::global::Global;

#[cfg(debug_assertions)]
const LOG_LEVEL: tracing::Level = tracing::Level::TRACE;
#[cfg(not(debug_assertions))]
const LOG_LEVEL: tracing::Level = tracing::Level::INFO;

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn run() {
    console_error_panic_hook::set_once();
    tracing_wasm::set_as_global_default_with_config(
        tracing_wasm::WASMLayerConfigBuilder::new()
            .set_max_level(LOG_LEVEL)
            .build()
    );
    tracing_log::LogTracer::init().expect("unable to set tracing_log logger");
    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on a window");
    let app_div = document.get_element_by_id("app").expect("must have a #app element!");
    yew::Renderer::<Global>::with_root(app_div)
        .render();
    debug!("running frontend");
}
