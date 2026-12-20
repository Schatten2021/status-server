use std::collections::HashMap;
use std::sync::Arc;
use bytecode::ByteCode;
use serde::Deserialize;
use auth::AttributeId;
use crate::ApiFilter;

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
#[must_use]
struct AuthAttributes {
    #[serde(default="ApiFilter::deny_all")]
    pub filter: ApiFilter,
    #[serde(default)]
    pub admin: bool,
}
#[derive(Debug, Clone)]
#[must_use]
/// The User of the API
pub struct User {
    // pub anonymous: bool,
    /// whether the user is an admin.
    pub admin: bool,
    /// filters specific to the user.
    pub filter: ApiFilter,
    /// filters inherited from the users roles.
    pub role_filters: Vec<ApiFilter>,
}
impl Default for User {
    fn default() -> Self {
        Self::ANONYMOUS
    }
}
impl User  {
    /// A User that isn't logged in.
    pub const ANONYMOUS: Self = Self {
        // anonymous: true,
        admin: false,
        filter: ApiFilter::DENY_ALL,
        role_filters: vec![],
    };

    /// loads an [`auth::User`] into an [`User`] for the API to use.
    pub fn load(user: &Arc<auth::User>, auth: &auth::Auth) -> Self {
        let (mut is_admin, filter) = match Self::get_attributes(&user.attributes) {
            None => (false, ApiFilter::DENY_ALL),
            Some(AuthAttributes { filter, admin }) => (admin, filter),
        };
        let role_filters = user.roles.iter()
            .filter_map(|role| auth.get_role(role))
            .filter_map(|role| Self::get_attributes(&role.attributes))
            .map(|AuthAttributes { filter, admin } | {
                is_admin |= admin;
                filter
            })
            .collect::<Vec<_>>();
        let this = Self {
            // anonymous: false,
            admin: is_admin,
            filter,
            role_filters,
        };
        trace!("loaded user: {this:?}");
        this
    }
    /// try to load a user from a session.
    pub fn load_from_session(session_id: &str, handle: &base::Handle) -> Self {
        let Some(auth) = handle.get_component::<auth::Auth>() else {
            trace!("auth disabled");
            return Self::ANONYMOUS;
        };
        let Some(user_id) = auth.user_id_from_session(session_id) else {
            trace!("invalid session");
            return Self::ANONYMOUS;
        };
        let Some(user) = auth.get_user(&user_id) else {
            trace!("unknown user");
            return Self::ANONYMOUS;
        };
        Self::load(user, &auth)
    }
    fn get_attributes(map: &HashMap<AttributeId, ByteCode>) -> Option<AuthAttributes> {
        let attr = map.get("api")?;
        match AuthAttributes::deserialize(attr) {
            Ok(v) => Some(v),
            Err(e) => {
                error!("error deserializing a user's API Attributes: {e}");
                None
            }
        }
    }
    /// checks whether the user is allowed to view a given element.
    #[must_use]
    pub fn allows_element(&self, element_id: &str) -> bool {
        self.admin ||
            self.filter.elements.allows(element_id) ||
            self.role_filters.iter().any(|f| f.elements.allows(element_id))
    }
    /// checks whether the user is allowed to view a certain attribute.
    #[must_use]
    pub fn allows_attribute(&self, attribute_id: &str) -> bool {
        self.admin ||
            self.filter.attributes.allows(attribute_id) ||
            self.role_filters.iter().any(|f| f.attributes.allows(attribute_id))
    }
}