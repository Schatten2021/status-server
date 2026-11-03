use std::any::TypeId;
use std::collections::HashMap;
use std::sync::{Arc, Weak};
use crate::backend::state::{InitializationError, State};
use crate::{Component, Element};

pub struct Handle {
    backend: Weak<State>,
    type_id: TypeId,
}
impl Handle {
    pub(crate) fn new<C: Component>(backend: &Arc<State>) -> Self {
        Self {
            backend: Arc::downgrade(backend),
            type_id: TypeId::of::<C>(),
        }
    }
    fn backend(&self) -> Result<Arc<State>, ServerNotPresent> {
        self.backend.upgrade().ok_or(ServerNotPresent)
    }
    pub fn try_add_dependency<C: Component>(&self) -> Result<Result<(), InitializationError<C>>, ServerNotPresent> {
        Ok(self.backend()?.register_dependency(self.type_id))
    }
    pub fn add_dependency<C: Component>(&self) -> Result<(), InitializationError<C>> {
        self.try_add_dependency::<C>().expect("Server already dropped!")
    }
    pub fn try_get_component<C: Component>(&self) -> Result<Option<parking_lot::ArcRwLockReadGuard<parking_lot::RawRwLock, C>>, ServerNotPresent> {
        Ok(self.backend()?.get_component::<C>()
            .map(|comp| comp.read_arc()))
    }
    pub fn get_component<C: Component>(&self) -> Option<parking_lot::ArcRwLockReadGuard<parking_lot::RawRwLock, C>> {
        self.try_get_component().expect("Server already dropped!")
    }
    pub fn try_get_component_mut<C: Component>(&self) -> Result<Option<parking_lot::ArcRwLockWriteGuard<parking_lot::RawRwLock, C>>, ServerNotPresent> {
        Ok(self.backend()?.get_component::<C>()
            .map(|comp| comp.write_arc()))
    }
    pub fn get_component_mut<C: Component>(&self) -> Option<parking_lot::ArcRwLockWriteGuard<parking_lot::RawRwLock, C>> {
        self.try_get_component_mut().expect("Server already dropped!")
    }
    pub fn try_get_element(&self, element: &str) -> Result<Option<Arc<Element>>, ServerNotPresent> {
        Ok(self.backend()?.get_element(element))
    }
    pub fn get_element(&self, element: &str) -> Option<Arc<Element>> {
        self.try_get_element(element).expect("Server already dropped!")
    }
    pub fn try_get_or_insert_element(&self, element: &str) -> Result<Arc<Element>, ServerNotPresent> {
        Ok(self.backend()?.add_element(element))
    }
    pub fn get_or_insert_element(&self, element: &str) -> Arc<Element> {
        self.try_get_or_insert_element(element).expect("Server already dropped!")
    }
    pub fn try_all_elements(&self) -> Result<HashMap<Box<str>, Arc<Element>>, ServerNotPresent> {
        Ok(self.backend()?.all_elements())
    }
    pub fn all_elements(&self) -> HashMap<Box<str>, Arc<Element>> {
        self.try_all_elements().expect("Server already dropped!")
    }
    pub fn try_reload_config(&self) -> Result<(), ServerNotPresent> {
        self.backend()?.reload_config();
        Ok(())
    }
    pub fn reload_config(&self) {
        self.try_reload_config().expect("Server already dropped!");
    }
    pub fn try_set_attribute(&self, element: &str, attribute: &str, value: crate::AttributeValue) -> Result<Option<Arc<crate::AttributeValue>>, ServerNotPresent> {
        Ok(self.backend()?.set_attribute(element, attribute, value))
    }
    pub fn set_attribute(&self, element: &str, attribute: &str, value: crate::AttributeValue) -> Option<Arc<crate::AttributeValue>> {
        self.try_set_attribute(element, attribute, value).expect("Server already dropped!")
    }
    pub fn try_delete_attribute(&self, element_id: &str, attribute: &str, recursive: bool) -> Result<Option<Arc<crate::AttributeValue>>, ServerNotPresent> {
        Ok(self.backend()?.delete_attribute(element_id, attribute, recursive))
    }
    pub fn delete_attribute(&self, element_id: &str, attribute: &str, recursive: bool) -> Option<Arc<crate::AttributeValue>> {
        self.try_delete_attribute(element_id, attribute, recursive).expect("Server already dropped!")
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, thiserror::Error)]
/// Error returned when the server was already dropped.
#[error("The server was already dropped before this component tried to access it.")]
pub struct ServerNotPresent;