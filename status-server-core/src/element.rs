use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use crate::AttributeValue;

pub struct Element {
    attributes: RwLock<HashMap<Box<str>, RwLock<Arc<Attribute>>>>,
}
impl Element {
    pub(crate) fn create() -> Arc<Self> {
        Arc::new(Self {
            attributes: RwLock::new(HashMap::new()),
        })
    }
    pub fn get(&self, attribute: &str) -> Option<Arc<Attribute>> {
        let mut iter = attribute.split('.');
        let id = iter.next().unwrap();
        let attributes = self.attributes.read();
        let attr = attributes.get(id)?;
        attr.read().get_attribute_no_create(iter)
    }
    pub fn get_or_insert(&self, attribute: &str) -> Arc<Attribute> {
        let mut iter = attribute.split('.');
        let id = iter.next().unwrap();
        if !self.attributes.read().contains_key(id) {
            let mut lock = self.attributes.write();
            let attr = Attribute::create();
            if let Some(old) = lock.insert(id.into(), RwLock::new(attr.clone())) {
                lock.insert(id.into(), old);
            }
        }
        // NOTE: we now know that `id` is in the map.
        self.attributes.read()[id].read().get_or_create_attribute(iter)
    }
    pub fn attributes(&self) -> HashMap<Box<str>, Arc<Attribute>> {
        self.attributes.read().iter()
            .map(|(k, attr)| (k.clone(), attr.read().clone()))
            .collect()
    }
    pub fn attribute_value_map(&self) -> HashMap<Box<str>, Arc<AttributeValue>> {
        let mut map = HashMap::new();
        for (id, attr) in &*self.attributes.read() {
            attr.read().sub_attribute_value_map(id, &mut map)
        }
        map
    }
}

/// An attribute of an [`Element`].
pub struct Attribute {
    value: RwLock<Option<Arc<AttributeValue>>>,
    sub_attributes: RwLock<HashMap<Box<str>, Arc<Attribute>>>,
}
impl Attribute {
    pub fn value(&self) -> Option<Arc<crate::AttributeValue>> {
        self.value.read().clone()
    }
    pub(crate) fn set_value(&self, new: Arc<crate::AttributeValue>) -> Option<Arc<crate::AttributeValue>> {
        let mut new = Some(new);
        core::mem::swap(&mut new, &mut *self.value.write());
        new
    }
    pub fn get_attribute(self: &Arc<Self>, path: &str) -> Arc<Attribute> {
        self.get_or_create_attribute(path.split('.'))
    }
    pub fn get_attribute_if_exists(self: &Arc<Self>, path: &str) -> Option<Arc<Attribute>> {
        self.get_attribute_no_create(path.split('.'))
    }
    pub fn sub_attributes(&self) -> HashMap<Box<str>, Arc<Attribute>> {
        self.sub_attributes.read().clone()
    }
    pub fn full_sub_attribute_value_map(&self) -> HashMap<Box<str>, Arc<AttributeValue>> {
        let mut map = HashMap::new();
        for (id, child) in &*self.sub_attributes.read() {
            child.sub_attribute_value_map(id, &mut map);
        }
        map
    }
    pub(crate) fn delete(&self, recursive: bool) -> Option<Arc<AttributeValue>> {
        let old = self.value.write().take();
        if !recursive { return old; }
        *self.sub_attributes.write() = HashMap::new();
        old
    }
}
impl Attribute {
    pub(crate) fn create() -> Arc<Self> {
        Arc::new(Self {
            value: RwLock::new(None),
            sub_attributes: RwLock::new(HashMap::new()),
        })
    }
    fn get_or_create_attribute<I, R>(self: &Arc<Self>, mut path: I) -> Arc<Attribute>
    where R: AsRef<str>,
          I: Iterator<Item=R>,
    {
        let Some(child_id) = path.next() else { return self.clone() };
        let child_id = child_id.as_ref();

        if let Some(child) = self.sub_attributes.read().get(child_id) {
            return child.get_or_create_attribute(path);
        }

        // we need to insert the new value.
        let mut lock = self.sub_attributes.write();
        if let Some(old)  = lock.insert(Box::from(child_id), Self::create()) {
            // Attribute got inserted by another thread while we were waiting for the write lock.
            // So use the old inserted attribute
            lock.insert(Box::from(child_id), old);
        }
        // NOTE: Since we now know that the value exists in the HashMap, we can use direct indexing.
        // downgrading here to minimize the time the Lock is not readable.
        let lock = parking_lot::RwLockWriteGuard::downgrade(lock);
        lock[child_id].get_or_create_attribute(path)
    }
    fn get_attribute_no_create<I, R>(self: &Arc<Self>, mut path: I) -> Option<Arc<Attribute>>
    where R: AsRef<str>,
          I: Iterator<Item=R>,
    {
        let Some(id) = path.next() else { return Some(self.clone()) };
        let lock = self.sub_attributes.read();
        let attr = lock.get(id.as_ref())?;
        attr.get_attribute_no_create(path)
    }
    fn sub_attribute_value_map(&self, prefix: &str, map: &mut HashMap<Box<str>, Arc<AttributeValue>>) {
        if let Some(value) = &*self.value.read() {
            map.insert(prefix.into(), value.clone());
        }
        for (id, child) in &*self.sub_attributes.read() {
            let prefix = format!("{prefix}.{id}");
            child.sub_attribute_value_map(&prefix, map);
        }
    }
}

