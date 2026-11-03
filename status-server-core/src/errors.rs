#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, thiserror::Error)]
/// Error returned when the server was already dropped.
#[error("The server was already dropped before this component tried to access it.")]
pub struct ServerNotPresent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InitializationError<C: crate::Component> {
    #[error("error initially configuring component: {0}")]
    ConfigError(C::ConfigError),
    #[error("error initializing component: {0}")]
    InitError(C::InitializationError),
    #[error("Component was set to be ignored by config")]
    Ignored,
}
