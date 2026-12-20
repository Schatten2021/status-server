#[async_trait::async_trait]
/// A single Component in a status-server.
pub trait Component: Sized + Send + Sync + 'static {
    /// The id of the component.
    ///
    /// This is the configuration key for this component.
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

    /// Errors that can occur while [initializing](Self::init) the component.
    type InitializationError: core::error::Error;
    /// Actually initializes the component.
    ///
    /// This should do things like dependency-management, registration of notification methods /
    /// request handlers, starting ping-tasks, etc.
    ///
    /// # Note
    /// The second handle passed into this function is equivalent to the one passed into [`Self::new`].
    fn init(&mut self, init_handle: crate::InitHandle, handle: crate::Handle) -> Result<(), Self::InitializationError> {
        let _ = (init_handle, handle);
        Ok(())
    }
    /// trigger a reconfiguration of the component.
    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError>;
}
