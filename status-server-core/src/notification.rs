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
impl Notification {
    /// creates a new notification.
    #[must_use]
    pub const fn new(element_id: Arc<str>, attribute_id: Arc<str>, change: Change) -> Self {
        Self { element_id, attribute_id, change }
    }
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
impl Change {
    /// returns the new value of the attribute, if the change set a new value.
    #[must_use]
    pub const fn new_value(&self) -> Option<&Arc<crate::AttributeValue>> {
        match self {
            Change::New(v) |
            Change::Change(_, v) => Some(v),
            Change::Delete(_) => None,
        }
    }
    /// returns the old value of the attribute, if the change removed an old value.
    #[must_use]
    pub const fn old_value(&self) -> Option<&Arc<crate::AttributeValue>> {
        match self {
            Change::New(_) => None,
            Change::Change(v, _) |
            Change::Delete(v) => Some(v)
        }
    }
}
