//! Types that are used when communicating via websockets.

use crate::api_type;

api_type!(
    /// A single WebSocket message.
    struct Message {
        /// The id of the element that changed.
        element_id: Box<str>,
        /// The id of the attribute that changed.
        attribute_id: Box<str>,
        /// The new value of the attribute (if set).
        new_val: Option<bytecode::ByteCode>,
    }
);
#[cfg(feature = "server-side-conversions")]
impl From<base::Notification> for Message {
    fn from(value: base::Notification) -> Self {
        Self {
            element_id: Box::from(&*value.element_id),
            attribute_id: Box::from(&*value.attribute_id),
            new_val: value.change.new_value()
                .map(|bc| (**bc).clone()),
        }
    }
}
api_type!(
    /// Messages that can be sent to the server via the websocket.
    enum UpstreamMessage {
        /// Represents that the user has logged in with the given session-id.
        Login(String),
    }
);