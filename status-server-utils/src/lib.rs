//! Utility functions and conventions for my status server.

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

pub mod status;
mod element_ext;
mod core_ext;
pub mod filter;
pub mod config;
#[cfg(any(feature = "test-macros", test))]
mod test_macros;

pub use status::{Status, ONLINE_ATTRIBUTE_ID};
pub use element_ext::ElementExt;
pub use core_ext::ServerExt;
