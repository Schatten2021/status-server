use std::collections::HashMap;
use std::sync::Arc;
use bytecode::ByteCode;
use serde::Deserialize;
use auth::AttributeId;
use utilities::filter::{AttributeIdMatcher, SingleFilter};

const fn deny_all<T>() -> SingleFilter<T> {
    SingleFilter::DENY_ALL
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
#[must_use]
pub struct ApiFilter {
    #[serde(alias="element", default="deny_all")]
    pub elements: SingleFilter<Box<str>>,
    #[serde(alias="attribute", default="deny_all")]
    pub attributes: SingleFilter<AttributeIdMatcher>,
}
impl ApiFilter {
    const DENY_ALL: Self = Self {
        elements: SingleFilter::DENY_ALL,
        attributes: SingleFilter::DENY_ALL,
    };
}
impl Default for ApiFilter {
    fn default() -> Self {
        Self::DENY_ALL
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
#[must_use]
struct AuthAttributes {
    #[serde(default)]
    pub filter: ApiFilter,
    #[serde(default)]
    pub admin: bool,
}
#[derive(Debug, Clone)]
#[must_use]
pub struct User {
    // pub anonymous: bool,
    pub admin: bool,
    pub filter: ApiFilter,
    pub role_filters: Vec<ApiFilter>,
}
impl Default for User {
    fn default() -> Self {
        Self::ANONYMOUS
    }
}
impl User  {
    pub const ANONYMOUS: Self = Self {
        // anonymous: true,
        admin: false,
        filter: ApiFilter::DENY_ALL,
        role_filters: vec![],
    };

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
        Self {
            // anonymous: false,
            admin: is_admin,
            filter,
            role_filters,
        }
    }
    pub fn try_logged_in(session_id: &str, handle: &base::Handle) -> Self {
        let Some(auth) = handle.get_component::<auth::Auth>() else { return Self::ANONYMOUS; };
        let Some(user_id) = auth.user_id_from_session(session_id) else { return Self::ANONYMOUS; };
        let Some(user) = auth.get_user(&user_id) else { return Self::ANONYMOUS; };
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
    #[must_use]
    pub fn allows_element(&self, element_id: &str) -> bool {
        self.admin ||
            self.filter.elements.allows(element_id) ||
            self.role_filters.iter().any(|f| f.elements.allows(element_id))
    }
    #[must_use]
    pub fn allows_attribute(&self, attribute_id: &str) -> bool {
        self.admin ||
            self.filter.attributes.allows(attribute_id) ||
            self.role_filters.iter().any(|f| f.attributes.allows(attribute_id))
    }
}