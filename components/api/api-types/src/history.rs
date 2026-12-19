
//! Types for requesting the History of an element's online-state or attribute.

use std::collections::HashMap;
use bytecode::ByteCode;
use crate::api_type;

api_type!(
    /// Requests the history of an attribute
    struct AttributeHistoryRequest {
        /// The element of which the attribute history is requested.
        element_id: String,
        /// The attribute whose history is being requested.
        attribute_id: String,
        /// The id of the session that the user is logged in with (if they are logged in).
        session_id: Option<String>,
    }
);
api_type!(
    /// A single element in an attribute's history.
    struct AttributeHistoryElement {
        /// The timestamp that the change was recorded
        timestamp: jiff::Timestamp,
        /// The new value (if any new value existed).
        ///
        /// A change to [`None`] indicates that the attribute was deleted.
        new_value: Option<ByteCode>,
    }
);
api_type!(
    /// The entire history of a single attribute
    struct AttributeHistory(Vec<AttributeHistoryElement>)
);
api_type!(
    /// requests the history of an element
    struct ElementHistoryRequest {
        /// the id of the element
        element_id: String,
        /// The id of the login session to be used.
        session_id: Option<String>,
    }
);
api_type!(
    /// The history of a single element.
    struct ElementHistory(HashMap<Box<str>, AttributeHistory>)
);
api_type!(
    /// Requests the global history.
    struct GlobalHistoryRequest {
        /// The id of the login session to be used.
        session_id: Option<String>,
    }
);
api_type!(
    /// The global history.
    struct GlobalHistory(HashMap<Box<str>, ElementHistory>)
);