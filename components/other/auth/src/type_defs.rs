use std::sync::Arc;

/// represents the ID of a single session.
pub type SessionId = Arc<str>;
/// The ID of a user.
pub type UserId = Arc<str>;
/// The ID of a role.
pub type RoleId = Arc<str>;
/// The ID of an attribute.
pub type AttributeId = Arc<str>;

/// Errors that can occur while trying to log a user in.
#[derive(Copy, Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LoginError {
    /// Any argon2 error.
    #[error("Error checking password hash: {0}")]
    HashError(#[from] argon2::password_hash::Error)
}
