//! Types for the API to ensure that both the frontend and backend expect the same data.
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

#[cfg(feature = "websockets")]
pub mod websocket;
#[cfg(feature = "history")]
pub mod history;
#[cfg(feature = "auth")]
pub mod auth;

use std::collections::HashMap;
use std::fmt::Debug;
#[cfg(feature = "server-side-conversions")]
use std::sync::Arc;

macro_rules! api_type {
    (
        $(#[$ty_attrs:meta])*
        struct $name:ident {$(
            $(#[$field_attr:meta])*
            $field_name:ident: $field_ty:ty
        ),* $(,)?}
    ) => {
        $(#[$ty_attrs])*
        #[derive(Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize)]
        pub struct $name {$(
            $(#[$field_attr])*
            pub $field_name: $field_ty,
        )*}
        impl $crate::ApiType for $name {}
    };
    ($(#[$ty_attrs:meta])*
    struct $name:ident($(#[$inner_attrs:meta])*$inner:ty)) => {
        $(#[$ty_attrs])*
        #[derive(Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize)]
        pub struct $name($(#[$inner_attrs])* pub $inner);
        impl $crate::ApiType for $name {}
    };

    (
        $(#[$ty_attrs:meta])*
        enum $name:ident {$(
            $(#[$variant_attr:meta])*
            $variant_name:ident$(($(#[$inner_attr:meta])*$inner:ty))?
        ),* $(,)?}
    ) => {
        $(#[$ty_attrs])*
        #[derive(Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize)]
        pub enum $name {$(
            $(#[$variant_attr])*
            $variant_name$(($(#[$inner_attr])* $inner))?,
        )*}
        impl $crate::ApiType for $name {}
    };
}
pub(crate) use api_type;

#[derive(Clone, Debug, PartialEq, serde::Deserialize, ::serde::Serialize)]
#[expect(private_bounds, reason="this is supposed to be private to prevent accidentally sending the\
 wrong type that might not be understood by the client.")]
/// A response sent by the api
pub enum ApiResponse<V: ApiType=(), E: ApiType=()> {
    /// The request was handled successfully
    Ok(V),
    /// Some server error occurred trying to process the request.
    /// No fault of the client.
    ServerError(ServerError),
    /// The client did something wrong.
    ClientError(E),
}
trait ApiType {}
impl ApiType for () {}
impl ApiType for String {}
impl ApiType for &'static str {}

api_type!(
/// Errors that happen on the server-side
struct ServerError {
    /// The id of the error.
    id: String,
    /// The error message.
    message: String,
});

api_type!(
    /// The state of an Element (Hashmap maps attribute_id -> attribute_value)
    struct State(HashMap<Box<str>, bytecode::ByteCode>)
);
#[cfg(feature = "server-side-conversions")]
impl From<&base::Element> for State {
    fn from(value: &base::Element) -> Self {
        Self(
            value.attribute_value_map()
                .into_iter()
                .map(|(k, v)| (k, (*v).clone()))
                .collect()
        )
    }
}
api_type!(
/// The current state of all elements (Hashmap maps element_id -> element_state).
struct States(HashMap<Box<str>, State>)
);
#[cfg(feature = "server-side-conversions")]
impl From<HashMap<Box<str>, Arc<base::Element>>> for States {
    fn from(value: HashMap<Box<str>, Arc<base::Element>>) -> Self {
        States(value.into_iter()
            .map(|(k, v)| (k, State::from(&*v)))
            .collect())
    }
}
