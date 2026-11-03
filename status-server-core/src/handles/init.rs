use crate::backend::state::State;
use crate::errors::InitializationError;
use std::any::TypeId;
use std::sync::{Arc, Weak};

pub struct InitHandle {
    state: Weak<State>,
    type_id: TypeId,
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
impl InitHandle {
    pub(crate) fn new<C: crate::Component>(state: Weak<State>) -> Self {
        Self {
            state,
            type_id: TypeId::of::<crate::backend::component_wrapper::Inner<C>>(),
        }
    }
    fn state(&self) -> Result<Arc<State>, crate::ServerNotPresent> {
        self.state.upgrade().ok_or(crate::ServerNotPresent)
    }
    function_impl!(fn add_dependency | try_add_dependency<D: crate::Component>(&self) -> Result<(), InitializationError<D>> {
        Ok(self.state()?.register_dependency(self.type_id))
    });
    function_impl!(fn add_request_hanlder | try_add_request_handler<H: crate::RequestHandler>(&self, handler: H) -> () {
        Ok(self.state()?.register_request_handler(handler, self.type_id))
    });
    function_impl!(fn add_notification_provider | try_add_notification_provider<P: crate::NotificationProvider>(&self, provider: P) -> () {
        Ok(self.state()?.register_notification_provider(provider, self.type_id))
    });
}