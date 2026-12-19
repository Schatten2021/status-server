use std::collections::HashMap;
use bytecode::ByteCode;
use api_types::{State, States};
use api_types::websocket::Message;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnlineState {
    #[default]
    None,
    Online,
    Offline,
    Degraded,
}
impl From<Option<ByteCode>> for OnlineState {
    fn from(value: Option<ByteCode>) -> Self {
        let Some(val) = value else { return Self::None; };
        match val {
            ByteCode::Bool(true) => Self::Online,
            ByteCode::Bool(false) => Self::Offline,
            ByteCode::U8(0) | ByteCode::U16(0) | ByteCode::U32(0) | ByteCode::U64(0) | ByteCode::U128(0) |
            ByteCode::I8(0) | ByteCode::I16(0) | ByteCode::I32(0) | ByteCode::I64(0) | ByteCode::I128(0) |
            ByteCode::F32(0.0) | ByteCode::F64(0.0) => Self::Offline,
            ByteCode::U8(1) | ByteCode::U16(1) | ByteCode::U32(1) | ByteCode::U64(1) | ByteCode::U128(1) |
            ByteCode::I8(1) | ByteCode::I16(1) | ByteCode::I32(1) | ByteCode::I64(1) | ByteCode::I128(1) |
            ByteCode::F32(1.0) | ByteCode::F64(1.0) => Self::Online,
            ByteCode::U8(2) | ByteCode::U16(2) | ByteCode::U32(2) | ByteCode::U64(2) | ByteCode::U128(2) |
            ByteCode::I8(2) | ByteCode::I16(2) | ByteCode::I32(2) | ByteCode::I64(2) | ByteCode::I128(2) |
            ByteCode::F32(0.5) | ByteCode::F64(0.5) => Self::Degraded,
            ByteCode::String(s) => match &*s.to_lowercase() {
                "online" => Self::Online,
                "offline" => Self::Offline,
                "degraded" => Self::Degraded,
                _ => Self::None,
            }
            ByteCode::Bytes(v) => match &*v.to_ascii_lowercase() {
                b"online" => Self::Online,
                b"offline" => Self::Offline,
                b"degraded" => Self::Degraded,
                _ => Self::None,
            }
            ByteCode::Enum(idx, id, val) => {
                if !matches!(*val, ByteCode::Unit) { return Self::Degraded; }
                match (idx, &*id.to_lowercase()) {
                    (0, "online") => Self::Online,
                    (1, "offline") => Self::Offline,
                    (2, "degraded") => Self::Degraded,
                    _ => Self::None,
                }
            }
            _ => Self::None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Element {
    pub online: OnlineState,
    pub name: Box<str>,
    pub attributes: HashMap<Box<str>, ByteCode>,
}
impl Element {
    pub fn new(id: &str) -> Self {
        Self {
            online: OnlineState::None,
            name: Box::from(id),
            attributes: HashMap::new(),
        }
    }
    pub fn load(mut attributes: HashMap<Box<str>, ByteCode>, id: &str) -> Self {
        let online = OnlineState::from(attributes.remove("online"));
        let name = match attributes.remove("name") {
            Some(ByteCode::String(name)) => Box::from(name),
            _ => Box::from(""),
        };
        Self {
            online,
            name,
            attributes,
        }
    }
    pub fn handle(&mut self, message: Message) {
        match &*message.attribute_id {
            "online" => self.online = OnlineState::from(message.new_val),
            "name" => match message.new_val {
                Some(ByteCode::String(name)) => self.name = name.into_boxed_str(),
                None => self.name = Box::from(""),
                Some(other) => {
                    self.name = Box::from("");
                    self.attributes.insert("name".into(), other);
                }
            }
            _ => {
                if let Some(new) = message.new_val {
                    self.attributes.insert(message.attribute_id, new);
                } else {
                    self.attributes.remove(&message.attribute_id);
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppState {
    pub data: HashMap<Box<str>, Element>,
    pub session_id: Option<Box<str>>,
}
impl AppState {
    pub fn handle(&mut self, message: Message) {
        if !self.data.contains_key(&message.element_id) {
            self.data.insert(message.element_id.clone(), Element::new(&message.element_id));
        }
        self.data.get_mut(&message.element_id).unwrap()
            .handle(message);
        trace!("current state: {self:?}");
    }
    pub fn overwrite(&mut self, States(states): States) {
        self.data = states.into_iter()
            .map(|(k, State(v))| {
                let v = Element::load(v, &k);
                (k, v)
            })
            .collect();
    }
}