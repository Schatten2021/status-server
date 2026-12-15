use std::collections::HashMap;
use std::sync::Arc;

pub type SessionId = Arc<str>;
pub type UserId = Arc<str>;
pub type RoleId = Arc<str>;
pub type AttributeId = Arc<str>;
pub type AttributeMap = HashMap<Box<str>, bytecode::ByteCode>;

#[derive(Copy, Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LoginError {
    #[error("Error checking password hash: {0}")]
    HashError(#[from] argon2::password_hash::Error)
}
