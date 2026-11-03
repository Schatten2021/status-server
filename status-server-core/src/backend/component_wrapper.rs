use std::any::TypeId;
use std::collections::HashSet;
use std::sync::Arc;
use parking_lot::RwLock;
use serde::Deserialize;
use untyped::Container;

#[expect(type_alias_bounds, reason="this makes it clearer when reading the code what this is for.\
The bound is information for the programmer, not the compiler in this case.")]
pub type Inner<Comp: crate::traits::Component> = Arc<RwLock<Comp>>;

/// # SAFETY
/// The type `Comp` MUST be the same as the one stored in the [`Container`].
unsafe fn reconfigure<Comp: crate::Component, Cont: Container<Inner<Comp>>>(untyped: &Cont, new_config: Option<toml::Value>) {
    let config = match new_config {
        None => Default::default(),
        Some(serialized) => match Comp::Config::deserialize(serialized) {
            Ok(v) => v,
            Err(e) => {
                error!("couldn't deserialize config of component \"{}\": {}", Comp::ID, e);
                return;
            }
        },
    };
    // SAFETY: The correctness of the type is guaranteed by the caller.
    let this = unsafe { Cont::read(untyped) };
    let this = this.clone();
    tokio::spawn(async move {
        match this.write_arc().reconfigure(config) {
            Ok(()) => {},
            Err(e) => {
                error!("couldn't reconfigure component \"{}\": {}", Comp::ID, e);
            }
        }
    });
}

pub(crate) struct ComponentInfo {
    pub required_by: HashSet<TypeId>,
    pub type_id: TypeId,
    pub id: &'static str,
}
impl ComponentInfo {
    pub fn new<C: crate::traits::Component>() -> Self {
        Self {
            required_by: HashSet::new(),
            type_id: TypeId::of::<C>(),
            id: C::ID,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct UntypedComponent<C=untyped::wrappers::Clone<untyped::Untyped>>{
    inner: C,
    reconfigure: unsafe fn(&C, Option<toml::Value>),
}

impl<Comp: crate::Component, Cont: Container<Inner<Comp>>> Container<Inner<Comp>> for UntypedComponent<Cont> {
    fn new(value: Inner<Comp>) -> Self {
        Self {
            inner: Cont::new(value),
            reconfigure: reconfigure::<Comp, Cont>,
        }
    }

    unsafe fn read(&self) -> &Inner<Comp> {
        // SAFETY: The safety-guarantees are ensured by the caller.
        unsafe { self.inner.read() }
    }

    unsafe fn write(&mut self) -> &mut Inner<Comp> {
        // SAFETY: The safety-guarantees are ensured by the caller.
        unsafe { self.inner.write() }
    }

    unsafe fn into_inner(self) -> Inner<Comp> {
        // SAFETY: The safety-guarantees are ensured by the caller.
        unsafe { self.inner.into_inner() }
    }
}

// SAFETY: The `Component<C>` wrapper only adds more function pointers and so is ContainerSend.
unsafe impl<C: untyped::wrappers::ContainerSend> untyped::wrappers::ContainerSend for UntypedComponent<C> {}
// SAFETY: The `Component<C>` wrapper only adds more function pointers and so is ContainerSync.
unsafe impl<C: untyped::wrappers::ContainerSync> untyped::wrappers::ContainerSync for UntypedComponent<C> {}

impl<C> UntypedComponent<C> {
    pub fn reconfigure(&self, value: Option<toml::Value>) {
        // SAFETY: The correctness of the type is ensured at creation time.
        unsafe { (self.reconfigure)(&self.inner, value) }
    }
}
