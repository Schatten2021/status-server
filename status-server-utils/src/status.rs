//! Module containing all [`Status`] related definitions.
use std::fmt::Formatter;
use bytecode::ByteCode;

/// The id of the attribute declaring whether an element is online.
pub const ONLINE_ATTRIBUTE_ID: &str = "online";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
/// Status that an [`base::Element`] can have.
pub enum Status {
    /// When the element is online.
    Online,
    /// When the online state of the element is degraded, but not fully offline.
    Degraded,
    /// When the element is offline.
    Offline,
}
impl Status {
    /// Checks whether the [`Status`] is online.
    #[must_use]
    pub const fn is_online(self) -> bool {
        matches!(self, Self::Online)
    }
    /// Checks whether the [`Status`] is offline.
    #[must_use]
    pub const fn is_offline(self) -> bool {
        matches!(self, Self::Offline)
    }
}
impl<'de> serde::Deserialize<'de> for Status {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::{
            Error,
            Unexpected
        };
        struct Visitor;
        impl serde::de::Visitor<'_> for Visitor {
            type Value = Status;
            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                write!(formatter, "a Status")
            }
            fn visit_i64<E: Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(match v {
                    0 => Status::Offline,
                    1 => Status::Online,
                    2 => Status::Degraded,
                    _ => return Err(E::invalid_value(Unexpected::Signed(v), &self)),
                })
            }
            fn visit_u64<E: Error>(self, v: u64) -> Result<Self::Value, E> {
                Ok(match v {
                    0 => Status::Offline,
                    1 => Status::Online,
                    2 => Status::Degraded,
                    _ => return Err(E::invalid_value(Unexpected::Unsigned(v), &self)),
                })
            }
            fn visit_f64<E: Error>(self, v: f64) -> Result<Self::Value, E> {
                Ok(match v {
                    0.0 => Status::Offline,
                    1.0 => Status::Online,
                    2.0 | 0.5 => Status::Degraded,
                    _ => return Err(E::invalid_value(Unexpected::Float(v), &self)),
                })
            }
            fn visit_str<E: Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(match &*v.to_lowercase() {
                    "online" => Status::Online,
                    "offline" => Status::Offline,
                    "degraded" => Status::Degraded,
                    _ => return Err(E::unknown_variant(v, &["Online", "Offline", "Degraded"])),
                })
            }
            fn visit_bytes<E: Error>(self, v: &[u8]) -> Result<Self::Value, E> {
                Ok(match &*v.to_ascii_lowercase() {
                    b"online" => Status::Online,
                    b"offline" => Status::Offline,
                    b"degraded" => Status::Degraded,
                    _ => return Err(E::invalid_value(Unexpected::Bytes(v), &self)),
                })
            }
            fn visit_none<E: Error>(self) -> Result<Self::Value, E> {
                Ok(Status::Offline)
            }
        }
        deserializer.deserialize_identifier(Visitor)
    }
}
impl serde::Serialize for Status {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if matches!(self, Self::Online) {
            return serializer.serialize_bool(true);
        }
        if matches!(self, Self::Offline) {
            return serializer.serialize_bool(false);
        }
        let idx = match self {
            Status::Online => 0,
            Status::Offline => 1,
            Status::Degraded => 2,
        };
        let variant = match self {
            Status::Online => "Online",
            Status::Degraded => "Degraded",
            Status::Offline => "Offline",
        };
        serializer.serialize_unit_variant("Status", idx, variant)
    }
}
impl core::fmt::Display for Status {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Status::Online => "online",
            Status::Degraded => "degraded",
            Status::Offline => "offline",
        })
    }
}
impl From<bool> for Status {
    fn from(value: bool) -> Self {
        if value { Self::Online } else { Self::Offline }
    }
}
impl From<Status> for bytecode::ByteCode {
    fn from(value: Status) -> Self {
        match value {
            Status::Online => ByteCode::Bool(true),
            Status::Degraded => ByteCode::String(value.to_string()),
            Status::Offline => ByteCode::Bool(false),
        }
    }
}
impl TryFrom<&ByteCode> for Status {
    type Error = NotAStatus;
    fn try_from(value: &ByteCode) -> Result<Self, Self::Error> {
        Ok(match value {
            ByteCode::Bool(false) => Status::Offline,
            ByteCode::Bool(true) => Status::Online,
            ByteCode::String(s) if &**s == "degraded" => Status::Degraded,
            _ => return Err(NotAStatus)
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, thiserror::Error)]
#[error("The Attribute's value wasn't converted from a Status.")]
/// Returned when the status-attribute's value wasn't a valid status.
pub struct NotAStatus;
