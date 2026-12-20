use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use argon2::PasswordVerifier;
use bytecode::ByteCode;
use crate::{RoleId, UserId};

mod data_map_serialization {
    use std::collections::HashMap;
    use bytecode::ByteCode;

    pub fn serialize<S: serde::Serializer>(this: &HashMap<Box<str>, ByteCode>, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut seq = serializer.serialize_map(Some(this.len()))?;
        for (k, v) in this {
            seq.serialize_entry(k, &bytecode::direct::SerializationWrapper(v))?;
        }
        seq.end()
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<HashMap<Box<str>, ByteCode>, D::Error> {
        use serde::Deserialize;
        let tmp = match HashMap::<Box<str>, bytecode::direct::DeserializationWrapper>::deserialize(deserializer) {
            Ok(v) => v,
            Err(e) => {
                error!("Error reading auth config: {e}");
                return Err(e);
            }
        };
        // Ok(HashMap::<Box<str>, bytecode::direct::DeserializationWrapper>::deserialize(deserializer)?
        Ok(tmp
            .into_iter()
            .map(|(k, bytecode::direct::DeserializationWrapper(v))| (k, v))
            .collect()
        )
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Config {
    #[serde(alias="users", default)]
    pub user: Vec<ConfigUser>,
    #[serde(alias="roles", default)]
    pub role: Vec<ConfigRole>,
    #[serde(with="utils::duration_parsing", default="utilities::config::times::day")]
    pub session_duration: jiff::SignedDuration,
}
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ConfigUser {
    pub username: Box<str>,
    pub password: Password,
    #[serde(default)]
    pub roles: HashSet<Box<str>>,
    #[serde(default)]
    #[serde(with="data_map_serialization")]
    pub attributes: HashMap<Box<str>, ByteCode>
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all="lowercase")]
pub enum Password {
    Plaintext(Box<str>),
    #[serde(alias="hash")]
    Hashed(Box<str>),
}
impl Default for Password {
    fn default() -> Self {
        Self::Plaintext(Box::from(""))
    }
}
impl Password {
    pub fn verify(&self, password: &str) -> Result<bool, argon2::password_hash::Error> {
        match self {
            Password::Plaintext(val) => Ok(&**val == password),
            Password::Hashed(hash) => {
                let hash = argon2::password_hash::phc::PasswordHash::new(hash)?;
                let verify = argon2::Argon2::default();
                match verify.verify_password(password.as_bytes(), &hash) {
                    Ok(()) => Ok(true),
                    Err(argon2::password_hash::Error::PasswordInvalid) => Ok(false),
                    Err(e) => Err(e),
                }
            }
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ConfigRole {
    pub name: Box<str>,
    #[serde(default)]
    #[serde(with="data_map_serialization")]
    pub attributes: HashMap<Box<str>, ByteCode>,
}
impl From<ConfigUser> for (UserId, Arc<crate::component::User>) {
    fn from(ConfigUser { username, password, roles, attributes }: ConfigUser) -> Self {
        (Arc::from(username), Arc::new(crate::component::User { 
            password, 
            roles, 
            attributes: attributes.into_iter()
                .map(|(k, v)| (k.into(), v))
                .collect(), 
        }))
    }
}
impl From<ConfigRole> for (RoleId, Arc<crate::component::Role>) {
    fn from(ConfigRole { name, attributes }: ConfigRole) -> Self {
        (
            Arc::from(name), 
            Arc::new(crate::component::Role { 
                attributes: attributes.into_iter()
                    .map(|(k, v)| (k.into(), v))
                    .collect() 
            })
        )
    }
}
