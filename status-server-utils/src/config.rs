//! Utility structs for declaring configuration as `Status` or similar.

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
/// Utility struct so that the actual configuration lives in `ID.status.`.
///
/// This is useful for distinguishing between Status providers and notification providers.
/// (e.g. for websites/E-Mails/etc.)
pub struct Status<T> {
    /// The actual config
    pub status: T
}
impl<T> Status<T> {
    /// creates a new [`Status`]
    pub const fn new(status: T) -> Self {
        Self { status }
    }
}
impl<T> From<T> for Status<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}


/// Utility struct so that the actual configuration lives in `ID.notification.` (or `ID.notify`).
///
/// This is useful for distinguishing between Status providers and notification providers.
/// (e.g. for websites/E-Mails/etc.)
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct Notification<T> {
    /// The actual config
    #[serde(alias="notifications", alias="notify")]
    pub notification: T,
}
impl<T> Notification<T> {
    /// creates a new [`Notification`] config struct.
    pub const fn new(val: T) -> Self {
        Self { notification: val }
    }
}
impl<T> From<T> for Notification<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}
/// Utility struct so that the actual configuration lives in `ID.frontend.`.
///
/// This is useful for distinguishing between Status providers and notification providers.
/// (e.g. for websites/E-Mails/etc.)
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct Frontend<T> {
    /// The actual config
    pub frontend: T,
}
impl<T> Frontend<T> {
    /// creates a new [`Frontend`] config struct.
    pub const fn new(val: T) -> Self {
        Self { frontend: val }
    }
}
impl<T> From<T> for Frontend<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}
#[cfg(feature = "default-times")]
pub mod times {
    //! Default time definitions.
    #![allow(missing_docs, reason="a lot of these names are self-explanatory.")]
    #[must_use]
    pub fn day() -> jiff::SignedDuration {
        jiff::SignedDuration::from_hours(24)
    }
    #[must_use]
    pub fn hour() -> jiff::SignedDuration {
        jiff::SignedDuration::from_hours(1)
    }
    #[must_use]
    pub fn minute() -> jiff::SignedDuration {
        jiff::SignedDuration::from_mins(1)
    }
}
