//! contains the types for [`Notification`]s.
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
/// A Notification sent out when an attribute is changed.
pub struct Notification {
    /// The id of the element that was changed.
    ///
    /// # Note
    /// This is an [`Arc<str>`] to make cloning much cheaper.
    pub element_id: Arc<str>,
    /// The id of the attribute that was changed.
    ///
    /// # Note
    /// This is an [`Arc<str>`] to make cloning much cheaper.
    pub attribute_id: Arc<str>,
    /// The actual change that occurred.
    pub change: Change,
}
#[derive(Clone, Debug, PartialEq)]
/// A change of an attribute.
///
/// Part of [`Notification`]
pub enum Change {
    /// The attribute was created (contains the new value).
    New(Arc<crate::AttributeValue>),
    /// The attribute was changed (contains both the old and the new value in the format `(old, new)`).
    Change(Arc<crate::AttributeValue>, Arc<crate::AttributeValue>),
    /// The attribute was deleted (contains the old value).
    Delete(Arc<crate::AttributeValue>),
}