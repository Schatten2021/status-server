/// Trait for types that can send out Notifications via some channel (e.g. E-Mail, Push, etc.)
pub trait NotificationProvider: 'static + Send + Sync {
    /// Notify via the specific channel about the [`Notification`]
    fn notify(&self, notification: crate::Notification);
}