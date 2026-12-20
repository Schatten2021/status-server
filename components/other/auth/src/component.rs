use crate::config::{Config, Password};
use crate::type_defs::LoginError;
use crate::{RoleId, SessionId, UserId};
use base::Handle;
use bytecode::ByteCode;
use rand::distr::SampleString;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use jiff::civil::time;
use parking_lot::RwLock;

/// Auth component for the status server.
#[derive(Debug, Default)]
pub struct Auth {
    users: HashMap<UserId, Arc<User>>,
    roles: HashMap<RoleId, Arc<Role>>,
    timeout_duration: jiff::SignedDuration,
    sessions: RwLock<HashMap<SessionId, (UserId, jiff::Timestamp)>>,
}
/// represents a user from the status server.
#[derive(Clone, Debug, Default)]
pub struct User {
    /// The password of the user.
    pub password: Password,
    /// The roles that the user has.
    pub roles: HashSet<Box<str>>,
    /// The attributes that are specific to this user.
    ///
    /// This can e.g. be a custom API configuration.
    ///
    /// # Note
    /// The API's permissions are including. You can't exclude a user from viewing an element that
    /// that user is allowed to view via their role.
    pub attributes: HashMap<Arc<str>, ByteCode>,
}
#[derive(Clone, Debug, Default)]
/// represents a role of a user.
pub struct Role {
    /// The attributes that every user of this role has.
    ///
    /// This can be e.g. a custom API configuration.
    pub attributes: HashMap<Arc<str>, ByteCode>,
}
impl base::Component for Auth {
    const ID: &'static str = "auth";
    type Config = Config;
    type ConfigError = !;

    fn new(Config { user, role, session_duration } : Self::Config, handle: Handle) -> Result<Self, Self::ConfigError> {
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_hours(1));
                let Some(this) = handle.get_component::<Self>() else { return; };
                this.remove_expired_sessions();
            }
        });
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
impl Auth {
    fn remove_expired_sessions(&self) {
        let now = jiff::Timestamp::now();
        self.sessions.write().retain(|_, (_, ts)| now - *ts <= self.timeout_duration);
    }
    fn generate_session_id() -> SessionId {
        use rand::distr::Alphanumeric;
        const SESSION_ID_LEN: usize = 256;
        let string = Alphanumeric.sample_string(&mut rand::rng(), SESSION_ID_LEN);
        string.into()
    }
    /// Attempts to log a user in with the given username & password.
    ///
    /// # Arguments
    ///
    /// * `username`: the Username of the user trying to log in.
    /// * `password`: the password of the user trying to log in.
    ///
    /// returns: Result<Option<Arc<str, Global>>, LoginError>
    pub fn try_login(&self,
                     username: &str,
                     password: &str
    ) -> Result<Option<SessionId>, LoginError> {
        trace!("trying to log user in");
        let Some((user_id, user)) = self.users.get_key_value(username) else {
            trace!("unknown user");
            return Ok(None);
        };
        if !user.password.verify(password)? {
            trace!("invalid password");
            return Ok(None);
        }
        trace!("valid password");
        let mut session_lock = self.sessions.write();
        // ensure that no two session ids overlap.
        let mut session_id = Self::generate_session_id();
        while session_lock.contains_key(&session_id) {
            session_id = Self::generate_session_id();
        }
        session_lock.insert(session_id.clone(), (user_id.clone(), jiff::Timestamp::now()));
        Ok(Some(session_id))
    }
    /// Returns the [`UserId`] belonging to the user that owns this session.
    ///
    /// # Arguments
    ///
    /// * `session_id`: The id of the session.
    ///
    /// returns: Option<Arc<str, Global>>
    pub fn user_id_from_session(&self, session_id: &str) -> Option<UserId> {
        let (user_id, timestamp) = self.sessions.read().get(session_id)?.clone();
        if (jiff::Timestamp::now() - timestamp) > self.timeout_duration {
            self.sessions.write().remove(session_id);
            None
        } else {
            Some(user_id.clone())
        }
    }
    /// returns a reference to the user based on their ID.
    pub fn get_user(&self, user: &str) -> Option<&Arc<User>> {
        self.users.get(user)
    }
    /// Returns a reference to the role based on its ID.
    pub fn get_role(&self, role: &str) -> Option<&Arc<Role>> {
        self.roles.get(role)
    }
}