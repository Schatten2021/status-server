use crate::backend::state::State;
use crate::{Component, Element};
use std::collections::HashMap;
use std::sync::{Arc, Weak};

pub struct Handle {
    backend: Weak<State>,
}
macro_rules! function_impl {
    (
        fn $try_name:ident |$func:ident $(<$($generic_name:ident: $generic_constraint:path),*>)?(&$self:ident $(, $arg_name:ident: $arg_ty:ty)*) -> $ret_ty:ty $content:block
    ) => {
        pub fn $try_name$(<$($generic_name: $generic_constraint),*>)?(&$self $(, $arg_name: $arg_ty)*) -> Result<$ret_ty, $crate::ServerNotPresent> $content
        pub fn $func$(<$($generic_name: $generic_constraint),*>)?(&$self $(, $arg_name: $arg_ty)*) -> $ret_ty {
            $self.$try_name($($arg_name),*).expect("Server already dropped")
        }
    };
}
impl Handle {
    pub(crate) fn new<C: Component>(backend: &Arc<State>) -> Self {
        Self {
            backend: Arc::downgrade(backend),
        }
    }
    fn backend(&self) -> Result<Arc<State>, crate::ServerNotPresent> {
        self.backend.upgrade().ok_or(crate::ServerNotPresent)
    }
    function_impl!(fn get_component | try_get_component<C: crate::Component>(&self) -> Option<parking_lot::ArcRwLockReadGuard<parking_lot::RawRwLock, C>> {
        Ok(self.backend()?.get_component::<C>()
            .map(|comp| comp.read_arc()))
    });
    function_impl!(fn get_component_mut | try_get_component_mut<C: crate::Component>(&self) -> Option<parking_lot::ArcRwLockWriteGuard<parking_lot::RawRwLock, C>> {
        Ok(self.backend()?.get_component::<C>()
            .map(|comp| comp.write_arc()))
    });
    function_impl!(fn get_element | try_get_element(&self, element: &str) -> Option<Arc<crate::Element>> {
        Ok(self.backend()?.get_element(element))
    });
    function_impl!(fn get_or_insert_element | try_get_or_insert_element(&self, element: &str) -> Arc<Element> {
        Ok(self.backend()?.add_element(element))
    });
    function_impl!(fn all_elements | try_all_elements(&self) -> HashMap<Box<str>, Arc<Element>> {
        Ok(self.backend()?.all_elements())
    });
    function_impl!(fn reload_config | try_reload_config(&self) -> () {
        self.backend()?.reload_config();
        Ok(())
    });
    function_impl!(fn set_attribute | try_set_attribute(&self, element: &str, attribute: &str, value: crate::AttributeValue) -> Option<Arc<crate::AttributeValue>> {
        Ok(self.backend()?.set_attribute(element, attribute, value))
    });
    function_impl!(fn delete_attribute | try_delete_attribute(&self, element_id: &str, attribute: &str, recursive: bool) -> Option<Arc<crate::AttributeValue>> {
        Ok(self.backend()?.delete_attribute(element_id, attribute, recursive))
    });
}