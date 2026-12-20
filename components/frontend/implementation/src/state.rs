use std::collections::{BTreeMap as Map, HashMap};
use std::fmt::{Debug, Formatter};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use bytecode::ByteCode;
use parking_lot::RwLock;
use api_types::{State, States};
use api_types::websocket::Message;

struct MapDebug<'a, K, V>(&'a Map<K, Rc<RwLock<V>>>);
impl<K: Debug, V: Debug> Debug for MapDebug<'_, K, V> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_map()
            .entries(self.0.iter()
                .map(|(k, v)| (k, v.read())))
            .finish()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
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
            ByteCode::U8(0) | ByteCode::U16(0) | ByteCode::U32(0) | ByteCode::U64(0) | ByteCode::U128(0) |
            ByteCode::I8(0) | ByteCode::I16(0) | ByteCode::I32(0) | ByteCode::I64(0) | ByteCode::I128(0) |
            ByteCode::F32(0.0) | ByteCode::F64(0.0) |
            ByteCode::Bool(false) => Self::Offline,

            ByteCode::U8(1) | ByteCode::U16(1) | ByteCode::U32(1) | ByteCode::U64(1) | ByteCode::U128(1) |
            ByteCode::I8(1) | ByteCode::I16(1) | ByteCode::I32(1) | ByteCode::I64(1) | ByteCode::I128(1) |
            ByteCode::F32(1.0) | ByteCode::F64(1.0) |
            ByteCode::Bool(true) => Self::Online,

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

fn hash<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}
#[derive(Clone, Debug)]
pub struct AttributeData {
    pub data: ByteCode,
    hash: u64,
}
impl AttributeData {
    pub fn new(data: ByteCode) -> Rc<RwLock<Self>> {
        Rc::new(RwLock::new(Self {
            hash: hash(&data),
            data,
        }))
    }
    pub fn update(&mut self) -> bool {
        let old_hash = self.hash;
        self.hash = hash(&self.data);
        old_hash == self.hash
    }
}
impl Hash for AttributeData {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.data.hash(state);
    }
}
pub type Attribute = Rc<RwLock<AttributeData>>;

#[derive(Clone, Default)]
pub struct ElementData {
    pub online: OnlineState,
    pub name: Box<str>,
    pub attributes: Map<Rc<str>, Attribute>,
    hash: u64,
}
impl Debug for ElementData {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ElementData")
            .field("online", &self.online)
            .field("name", &self.name)
            .field("attributes", &MapDebug(&self.attributes))
            .field("hash", &self.hash)
            .finish()
    }
}
impl ElementData {
    pub fn new() -> Self {
        Self {
            online: OnlineState::None,
            name: Box::from(""),
            attributes: Map::new(),
            hash: 0,
        }
    }
    fn calculate_hash(online: OnlineState, name: &str, attrs: &Map<Rc<str>, Attribute>) -> u64 {
        let mut hasher = DefaultHasher::new();
        online.hash(&mut hasher);
        name.hash(&mut hasher);
        for (k, v) in attrs {
            k.hash(&mut hasher);
            v.read().hash(&mut hasher);
        }
        hasher.finish()
    }
    pub fn update(&mut self) -> bool {
        let old_hash = self.hash;
        self.hash = Self::calculate_hash(self.online, &self.name, &self.attributes);
        old_hash == self.hash
    }
    pub fn load(mut attributes: HashMap<Box<str>, ByteCode>) -> Self {
        let online = OnlineState::from(attributes.remove("online"));
        let name: Box<str> = match attributes.remove("name") {
            Some(ByteCode::String(name)) => Box::from(name),
            _ => Box::from(""),
        };
        let attributes = attributes.into_iter()
            .map(|(k, v)| (Rc::from(k), AttributeData::new(v)))
            .collect::<Map<_, _>>();
        let hash = Self::calculate_hash(online, &name, &attributes);
        Self {
            online,
            name,
            attributes,
            hash,
        }
    }
    pub fn handle(&mut self, message: Message) {
        if &*message.attribute_id == "online" {
            self.online = OnlineState::from(message.new_val);
            return;
        }
        if &*message.attribute_id == "name" {
            match message.new_val {
                Some(ByteCode::String(name)) => {
                    self.name = name.into_boxed_str();
                    return;
                },
                None => {
                    self.name = Box::from("");
                    return;
                },
                Some(_) => {
                    self.name = Box::from("");
                }
            }
        }
        if let Some(new) = message.new_val {
            if let Some(attr) = self.attributes.get(&*message.attribute_id) {
                attr.write().data = new;
            } else {
                self.attributes.insert(Rc::from(message.attribute_id), AttributeData::new(new));
            }
        } else {
            self.attributes.remove(&*message.attribute_id);
        }
    }
}
pub type Element = Rc<RwLock<ElementData>>;
#[derive(Clone, Default)]
pub struct AppState {
    pub data: Rc<RwLock<Map<Box<str>, Element>>>,
}
impl Debug for AppState {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(&MapDebug(&self.data.read()), f)
    }
}
impl AppState {
    pub fn handle(&mut self, message: Message) {
        let mut data = self.data.write();
        if !data.contains_key(&message.element_id) {
            data.insert(message.element_id.clone(), Rc::new(RwLock::new(ElementData::new())));
        }
        data.get_mut(&message.element_id).unwrap()
            .write().handle(message);
        drop(data);
        // trace!("current state: {self:?}");
    }
    pub fn overwrite(&mut self, States(states): States) {
        *self.data.write() = states.into_iter()
            .map(|(k, State(v))| {
                let v = Rc::new(RwLock::new(ElementData::load(v)));
                (k, v)
            })
            .collect();
    }
}