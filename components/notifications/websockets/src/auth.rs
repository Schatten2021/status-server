use std::collections::HashMap;
use bytecode::ByteCode;
use serde::Deserialize;
use auth::AttributeId;
use utilities::filter::Filter;

#[derive(Clone, Debug)]
pub struct WebsocketUser {
    #[cfg(feature = "api")]
    pub api_user: api::User,
    pub filter: Filter,
    pub role_filters: Vec<Filter>,
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
struct WebsocketAttributes {
    #[serde(default)]
    pub filter: Filter,
}
impl WebsocketUser {
    pub const ANONYMOUS: Self = Self {
        #[cfg(feature = "api")]
        api_user: api::User::ANONYMOUS,
        filter: Filter::DENY_ALL,
        role_filters: vec![],
    };
    pub fn load(session_id: &str, handle: &base::Handle) -> Self {
        let Some(auth) = handle.get_component::<auth::Auth>() else { return Self::ANONYMOUS };
        let Some(user_id) = auth.user_id_from_session(session_id) else { return Self::ANONYMOUS };
        let Some(user) = auth.get_user(&user_id) else { return Self::ANONYMOUS };
        #[cfg(feature = "api")]
        let api_user = api::User::load(user, &auth);
        let user_filter = Self::get_attributes(&user.attributes)
            .map_or(Filter::DENY_ALL, |WebsocketAttributes { filter }| filter);
        let role_filters = user.roles.iter()
            .filter_map(|id| auth.get_role(id))
            .filter_map(|role| Self::get_attributes(&role.attributes))
            .map(|WebsocketAttributes { filter }| filter)
            .collect::<Vec<_>>();
        Self {
            #[cfg(feature = "api")]
            api_user,
            filter: user_filter,
            role_filters,
        }
    }
    fn get_attributes(map: &HashMap<AttributeId, ByteCode>) -> Option<WebsocketAttributes> {
        let attr = map.get("ws")
            .or_else(|| map.get("websocket"))
            .or_else(|| map.get("socket"))?;
        match WebsocketAttributes::deserialize(attr) {
            Ok(v) => Some(v),
            Err(e) => {
                error!("error deserializing user's websocket config: {e}");
                None
            }
        }
    }
    #[cfg(feature = "api")]
    pub fn allows(&self, notif: &base::Notification) -> bool {
        self.api_user.admin ||
            self.api_user.allows_attribute(&notif.attribute_id) ||
            self.api_user.allows_element(&notif.element_id) ||
            self.filter.allows(notif) ||
            self.role_filters.iter().any(|f| f.allows(notif))
    }
    #[cfg(not(feature = "api"))]
    pub fn allows(&self, notif: &base::Notification) -> bool {
        self.filter.allows(notif) ||
            self.role_filters.iter().any(|f| f.allows(notif))
    }
}