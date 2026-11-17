
//! Types for requesting the History of an element's online-state or attribute.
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

// TODO: check whether I want to keep this.
api_type!(
    /// Requests the online-state history of an element
    struct OnlineStateHistoryRequest {
        /// The id of the element whose online-state history is being requested.
        element_id: String,
        /// The id of the session that the user is logged in with (if they are logged in).
        session_id: Option<String>,
    }
);
api_type!(
    /// A single element in an element's online-state history
    struct OnlineStateHistoryElement {
        /// The timestamp that the change was recorded
        timestamp: jiff::Timestamp,
        /// The new online-state of hte element.
        new_state: bool,
    }
);
api_type!(
    /// The entire history of a single element's online-state
    struct OnlineStateHistory(Vec<OnlineStateHistoryElement>)
);