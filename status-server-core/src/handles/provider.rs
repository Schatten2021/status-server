use super::function_impl;
use crate::backend::state::State;
use std::collections::HashMap;
use std::sync::{Arc, Weak};

/// Handle to the Backend server for components.
/// 
/// # Note
/// Both [`Handle`] and [`crate::InitHandle`] have [`Weak`] only have [`Weak`] references to the backend, so all
/// functions have a `try_foo` alternative that doesn't panic if the underlying backend was dropped.
#[derive(Clone, Debug)]
pub struct Handle {
    backend: Weak<State>,
}
impl Handle {
    pub(crate) fn new(backend: &Arc<State>) -> Self {
        Self {
            backend: Arc::downgrade(backend),
        }
    }
    fn backend(&self) -> Result<Arc<State>, crate::ServerNotPresent> {
        self.backend.upgrade().ok_or(crate::ServerNotPresent)
    }
    function_impl!(
        /// Retrieves a reference to another [`crate::Component`] from the backend.
        fn get_component | try_get_component<C: crate::Component>(&self) -> Option<crate::ComponentRef<C>> {
            Ok(self.backend()?.get_component::<C>()
                .map(|comp| comp.read_arc())
                .map(crate::ComponentRef::<C>))
        }
    );
    function_impl!(
        /// Retrieves a mutable reference to another [`crate::Component`] from the backend.
        fn get_component_mut | try_get_component_mut<C: crate::Component>(&self) -> Option<crate::ComponentRefMut<C>> {
            Ok(self.backend()?.get_component::<C>()
                .map(|comp| comp.write_arc())
                .map(crate::ComponentRefMut::<C>))
        }
    );
    function_impl!(
        /// Retrieves an [`crate::Element`] from the backend.
        fn get_element | try_get_element(&self, element: &str) -> Option<Arc<crate::Element>> {
            Ok(self.backend()?.get_element(element))
        }
    );
    function_impl!(
        /// Retrieves an [`crate::Element`] from the backend, inserting it if it doesn't already exist.
        fn get_or_insert_element | try_get_or_insert_element(&self, element: &str) -> Arc<crate::Element> {
            Ok(self.backend()?.add_element(element))
        }
    );
    function_impl!(
        /// Retrieves a map of all [`crate::Element`] that the backend currently has.
        fn all_elements | try_all_elements(&self) -> HashMap<Box<str>, Arc<crate::Element>> {
            Ok(self.backend()?.all_elements())
        }
    );
    function_impl!(
        /// Triggers a reload of the backend.
        /// 
        /// This re-reads the entire configuration file and reconfigures every component.
        fn reload_config | try_reload_config(&self) -> () {
            self.backend()?.reload_config();
            Ok(())
        }
    );
    function_impl!(
        /// Sets an attribute.
        /// 
        /// # Note
        /// This is a function on the handle, since the backend needs to know when an attribute is
        /// set to send out [`crate::Notification`]s to all [`crate::NotificationProvider`]s.
        fn set_attribute | try_set_attribute(&self, element: &str, attribute: &str, value: crate::AttributeValue) -> Option<Arc<crate::AttributeValue>> {
            Ok(self.backend()?.set_attribute(element, attribute, value))
        }
    );
    function_impl!(
        /// Deletes an attribute of an element.
        ///
        /// # Note
        /// This is a function on the handle, since the backend needs to know when an attribute is
        /// deleted to send out [`crate::Notification`]s to all [`crate::NotificationProvider`]s.
        fn delete_attribute | try_delete_attribute(&self, element_id: &str, attribute: &str, recursive: bool) -> Option<Arc<crate::AttributeValue>> {
            Ok(self.backend()?.delete_attribute(element_id, attribute, recursive))
        }
    );
}