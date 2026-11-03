//! Contains all the different handles to the backend.

mod owning;
mod provider;
mod init;

pub use owning::Server;
pub use provider::Handle;
pub use init::InitHandle;
macro_rules! function_impl {
    (
        $(#[$meta:meta])*
        fn $func:ident |$try_name:ident $(<$($generic_name:ident: $generic_constraint:path),*>)?(&$self:ident $(, $arg_name:ident: $arg_ty:ty)*) -> $ret_ty:ty $content:block
    ) => {
        /// Non-panicking version of 
        #[doc=concat!("[`Self::", stringify!($func), "`]")]
        pub fn $try_name$(<$($generic_name: $generic_constraint),*>)?(&$self $(, $arg_name: $arg_ty)*) -> Result<$ret_ty, $crate::ServerNotPresent> $content
        $(#[$meta])*
        /// # Panics
        /// When the underlying Backend has been dropped.
        pub fn $func$(<$($generic_name: $generic_constraint),*>)?(&$self $(, $arg_name: $arg_ty)*) -> $ret_ty {
            $self.$try_name($($arg_name),*).expect("Server already dropped")
        }
    };
}
use function_impl;
/// A reference to another component.
pub struct ComponentRef<C: crate::Component>(pub(crate) parking_lot::ArcRwLockReadGuard<parking_lot::RawRwLock, C>);
impl<C: crate::Component> std::ops::Deref for ComponentRef<C> {
    type Target = C;
    fn deref(&self) -> &Self::Target {
        self.0.deref()
    }
}
/// A mutable reference to another component.
pub struct ComponentRefMut<C: crate::Component>(pub(crate) parking_lot::ArcRwLockWriteGuard<parking_lot::RawRwLock, C>);
impl<C: crate::Component> std::ops::Deref for ComponentRefMut<C> {
    type Target = C;
    fn deref(&self) -> &Self::Target {
        self.0.deref()
    }
}
impl<C: crate::Component> std::ops::DerefMut for ComponentRefMut<C> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0.deref_mut()
    }
}