//! Core Infrastructure crate for my Status server.
//!
//! This crate contains all the necessary definitions & wiring to allow the creation of
//! [`Component`]s and [`NotificationProvider`]s.
//!
//! Most importantly are:
//! - [`ServerHandle`]: for interacting with the backend (initializing the server, etc.)
//! - [`Component`]: for building components, getting access to new element-/notification-types
//! - [`NotificationProvider`]: for actually sending out notifications
//! - [`ComponentHandle`]: Handle for [`Components`] to interact with the server.
//!     - IMPORTANT: These are customized for each [`Component`]. Do not switch these between
//!                  components, or it will appear that the other component is sending the messages.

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

pub mod handles;
mod backend;
pub mod traits;
pub mod element;
mod config;
pub mod notification;
pub mod errors;

// reexport at the crate root for more convenient access
pub use prelude::*;

#[macro_use]
extern crate tracing;

pub mod prelude {
    //! Module containing everything you might want to use.
    //!
    //! This module is also exported at the crate root, but since you might want to import the
    //! other modules, they are here as well for your convenience.
    pub use crate::handles::{Server, Handle, InitHandle};
    pub use crate::notification::{Notification, Change};
    pub use crate::traits::{RequestHandler, Component, NotificationProvider};
    pub use crate::element::{Element, Attribute};
    pub use crate::errors::{InitializationError, ServerNotPresent};
    pub use bytecode::ByteCode as AttributeValue;
}

