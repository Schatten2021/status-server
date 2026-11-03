use crate::backend::state::{InitializationError, State};
use std::any::TypeId;
use std::sync::{Arc, Weak};
use crate::handles::ServerNotPresent;

pub struct InitHandle {
    state: Weak<State>,
    type_id: TypeId,
}
macro_rules! function_impl {
    (
        fn $try_name:ident |$func:ident $(<$($generic_name:ident: $generic_constraint:path),*>)?(&$self:ident $(, $arg_name:ident: $arg_ty:ty)*) -> $ret_ty:ty $content:block
    ) => {
        pub fn $try_name$(<$($generic_name: $generic_constraint),*>)?(&$self $(, $arg_name: $arg_ty)*) -> Result<$ret_ty, ServerNotPresent> $content
        pub fn $func$(<$($generic_name: $generic_constraint),*>)?(&$self $(, $arg_name: $arg_ty)*) -> $ret_ty {
            $self.$try_name($($arg_name),*).expect("Server already dropped")
        }
    };
}
impl InitHandle {
    pub(crate) fn new<C: crate::Component>(state: Weak<State>) -> Self {
        Self {
            state,
            type_id: TypeId::of::<C>(),
        }
    }
    fn state(&self) -> Result<Arc<State>, ServerNotPresent> {
        self.state.upgrade().ok_or(ServerNotPresent)
    }
    pub fn try_add_dependency<C: crate::Component>(&self) -> Result<Result<(), InitializationError<C>>, ServerNotPresent> {
        Ok(self.state()?.register_dependency(self.type_id))
    }
    pub fn add_dependency<C: crate::Component>(&self) -> Result<(), InitializationError<C>> {
        self.try_add_dependency().expect("Server already dropped!")
    }
    pub fn try_add_request_handler<H: crate::traits::RequestHandler>(&self, handler: H) -> Result<(), ServerNotPresent> {
        self.state()?.register_request_handler(handler, self.type_id);
        Ok(())
    }
    pub fn add_request_handler<H: crate::traits::RequestHandler>(&self, handler: H) {
        self.try_add_request_handler(handler).expect("Server already dropped!")
    }
    function_impl!(fn add_notification_provider | try_add_notification_provider<P: crate::traits::NotificationProvider>(&self, provider: P) -> () {
        Ok(self.state()?.register_notification_provider(provider, self.type_id))
    });
}