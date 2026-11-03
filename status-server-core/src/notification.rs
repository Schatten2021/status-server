use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct Notification {
    pub element_id: Arc<str>,
    pub attribute_id: Arc<str>,
    pub change: Change,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    New(Arc<crate::AttributeValue>),
    Change(Arc<crate::AttributeValue>, Arc<crate::AttributeValue>),
    Delete(Arc<crate::AttributeValue>),
}