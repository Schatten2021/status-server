/// Trait for types that can send out Notifications via some channel (e.g. E-Mail, Push, etc.)
pub trait NotificationProvider: 'static + Send + Sync {
    /// Sends out the [`crate::Notification`]
    fn notify(&self, notification: crate::Notification);
}