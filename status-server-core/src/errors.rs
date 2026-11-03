//! Contains all errors for this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, thiserror::Error)]
/// Error returned when the server was already dropped.
#[error("The server was already dropped before this component tried to access it.")]
pub struct ServerNotPresent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
/// Errors that can happen during initialization of a component
pub enum InitializationError<C: crate::Component> {
    /// The component couldn't be configured. (see [`crate::Component::new`])
    #[error("error initially configuring component: {0}")]
    ConfigError(C::ConfigError),

    /// The component couldn't be initialized. (see [`crate::Component::init`])
    #[error("error initializing component: {0}")]
    InitError(C::InitializationError),

    /// The component was ignored due to the config.
    #[error("Component was set to be ignored by config")]
    Ignored,
}
