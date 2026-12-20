//! Core Infrastructure crate for my Status server.
//!
//! This crate primarily contains the [`Server`], the traits ([`Component`],
//! [`NotificationProvider`], [`RequestHandler`]) and all the other "background" types
//! ([`Notification`], [`Element`], [`Attribute`]) that make up the core infrastructure for
//! my status server.
//!
//! If you're developing for this, check out [`prelude`], which contains all types you might want to
//! use. These are also exported at the crate root, but if you probably don't want to import the
//! modules that contain these types.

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
pub use config::{Config, Global, Ignored};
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
    pub use crate::handles::{Server, Handle, InitHandle, ComponentRef, ComponentRefMut};
    pub use crate::notification::{Notification, Change};
    pub use crate::traits::{RequestHandler, Component, NotificationProvider};
    pub use crate::element::{Element, Attribute};
    pub use crate::errors::{InitializationError, ServerNotPresent};
    pub use bytecode::ByteCode as AttributeValue;
}

