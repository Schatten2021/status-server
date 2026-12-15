use crate::config::{Config, Password};
use crate::type_defs::LoginError;
use crate::{RoleId, SessionId, UserId};
use base::Handle;
use bytecode::ByteCode;
use rand::distr::SampleString;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use parking_lot::RwLock;

#[derive(Debug, Default)]
pub struct Auth {
    users: HashMap<UserId, Arc<User>>,
    roles: HashMap<RoleId, Arc<Role>>,
    timeout_duration: jiff::SignedDuration,
    sessions: RwLock<HashMap<SessionId, UserId>>,
}
#[derive(Clone, Debug, Default)]
pub struct User {
    pub password: Password,
    pub roles: HashSet<Box<str>>,
    pub attributes: HashMap<Arc<str>, ByteCode>,
}
#[derive(Clone, Debug, Default)]
pub struct Role {
    pub attributes: HashMap<Arc<str>, ByteCode>,
}
impl base::Component for Auth {
    const ID: &'static str = "auth";
    type Config = Config;
    type ConfigError = !;

    fn new(Config { user, role, session_duration } : Self::Config, _handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self {
            users: user.into_iter()
                .map(Into::into)
                .collect(),
            roles: role.into_iter()
                .map(Into::into)
                .collect(),
            timeout_duration: session_duration,
            sessions: RwLock::new(HashMap::new()),
        })
    }

    type InitializationError = !;

    fn reconfigure(&mut self, Config { user, role, session_duration }: Self::Config) -> Result<(), Self::ConfigError> {
        self.users = user.into_iter()
            .map(Into::into)
            .collect();
        self.roles = role.into_iter()
            .map(Into::into)
            .collect();
        self.timeout_duration = session_duration;
        Ok(())
    }
}
macro_rules! tri {
    ($val:expr) => {
        match $val {
            Some(v) => v,
            None => return Ok(None),
        }
    };
}
impl Auth {
    fn generate_session_id() -> SessionId {
        use rand::distr::Alphanumeric;
        const SESSION_ID_LEN: usize = 256;
        let string = Alphanumeric.sample_string(&mut rand::rng(), SESSION_ID_LEN);
        string.into()
    }
    pub fn try_login(&self, username: &str, password: &str) -> Result<Option<SessionId>, LoginError> {
        let (user_id, user) = tri!(self.users.get_key_value(username));
        if !user.password.verify(password)? { return Ok(None) }
        let mut session_lock = self.sessions.write();
        // ensure that no two session ids overlap.
        let mut session_id = Self::generate_session_id();
        while session_lock.contains_key(&session_id) {
            session_id = Self::generate_session_id();
        }
        session_lock.insert(session_id.clone(), user_id.clone());
        Ok(Some(session_id))
    }
    pub fn user_id_from_session(&self, session_id: &SessionId) -> Option<UserId> {
        self.sessions.read().get(session_id).cloned()
    }
    pub fn get_user(&self, user: &str) -> Option<&Arc<User>> {
        self.users.get(user)
    }
    pub fn get_role(&self, role: &str) -> Option<&Arc<Role>> {
        self.roles.get(role)
    }
}