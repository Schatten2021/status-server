use crate::backend::state::State;
use crate::errors::InitializationError;
use std::any::TypeId;
use super::function_impl;
use std::sync::{Arc, Weak};

/// A given to a [`crate::Component`] when initializing it.
///
/// This should only be used during initialization.
///
/// This is not [`Clone`]able, since it's only meant to be used during initialization.
///
/// # Note
/// Both [`crate::Handle`] and [`InitHandle`] only have [`Weak`] references to the backend, so all
/// functions have a `try_foo` alternative that doesn't panic if the underlying backend was dropped.
#[derive(Debug)]
pub struct InitHandle {
    state: Weak<State>,
    type_id: TypeId,
}
impl InitHandle {
    pub(crate) fn new<C: crate::Component>(state: &Arc<State>) -> Self {
        Self {
            state: Arc::downgrade(state),
            type_id: TypeId::of::<crate::backend::component_wrapper::Inner<C>>(),
        }
    }
    fn state(&self) -> Result<Arc<State>, crate::ServerNotPresent> {
        self.state.upgrade().ok_or(crate::ServerNotPresent)
    }
    function_impl!(
        /// Adds a dependency to the Backend.
        fn add_dependency | try_add_dependency<D: crate::Component>(&self) -> Result<(), InitializationError<D>> {
            Ok(self.state()?.register_dependency(self.type_id))
        }
    );
    function_impl!(
        /// Adds a [`crate::RequestHandler`] from this component to the Backend.
        ///
        /// # Note
        /// This [`crate::RequestHandler`] is also removed if this component is removed.
        fn add_request_handler | try_add_request_handler<H: crate::RequestHandler>(&self, handler: H) -> () {
            self.state()?.register_request_handler(handler, self.type_id);
            Ok(())
        }
    );
    function_impl!(
        /// Adds a [`crate::NotificationProvider`] from this component to the Backend.
        ///
        /// # Note
        /// This [`crate::RequestHandler`] is also removed if this component is removed.
        fn add_notification_provider | try_add_notification_provider<P: crate::NotificationProvider>(&self, provider: P) -> () {
            self.state()?.register_notification_provider(provider, self.type_id);
            Ok(())
        }
    );
}