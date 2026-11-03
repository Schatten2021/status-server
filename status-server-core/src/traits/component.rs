#[async_trait::async_trait]
/// A single Component in a server.
pub trait Component: Sized + Send + Sync + 'static {
    /// The id of the component.
    ///
    /// This is used to identify the config key for this component.
    const ID: &'static str;

    /// The type of the config.
    ///
    /// The original toml config will be further parsed down into this.
    type Config: serde::Serialize + for<'de> serde::Deserialize<'de> + Default + Send + Sync;
    /// Errors that can occur while configuring the server.
    type ConfigError: core::error::Error;
    /// This should only create the absolutely necessary configuration so that a struct exists.
    ///
    /// Any actual initialization (dependency-management, etc.) should be done via [`Self::init`].
    fn new(config: Self::Config, handle: crate::Handle) -> Result<Self, Self::ConfigError>;

    type InitializationError: core::error::Error;
    /// Actually initializes the component.
    ///
    /// This should do things like dependency-management, registration of notification methods,
    /// request handlers, etc.
    fn init(&mut self, init_handle: crate::InitHandle) -> Result<(), Self::InitializationError> {
        let _ = init_handle;
        Ok(())
    }
    /// trigger a reconfiguration of the component.
    ///
    /// # Note
    /// When reconfiguring, a component must not call a function on the [`ComponentHandle`] that
    /// requires other components (such as [`ComponentHandle::add_component_dependency`] or similar),
    /// as that could result in a deadlock.
    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError>;
}
