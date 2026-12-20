use serde::Deserialize;
use crate::Status;

/// Extension trait for the different handles.
pub trait ServerExt {
    /// Sets the status for an element.
    fn set_status(&self, element_id: &str, status: Status);
    /// Sets an attribute to a serializable value.
    fn set_attribute<V: serde::Serialize>(&self, element_id: &str, attribute_id: &str, value: V) -> Result<(), <bytecode::ByteCodeSerializer as serde::Serializer>::Error>;
    /// returns an attribute as a serializable value.
    fn get_attribute<V: for<'de> serde::Deserialize<'de>>(&self, element_id: &str, attribute_id: &str) -> Result<Option<V>, <bytecode::ByteCode as serde::Deserializer<'_>>::Error>;
}
impl ServerExt for base::Handle {
    fn set_status(&self, element_id: &str, status: Status) {
        self.set_attribute(element_id, crate::ONLINE_ATTRIBUTE_ID, status.into());
    }
    fn set_attribute<V: serde::Serialize>(&self, element_id: &str, attribute_id: &str, value: V) -> Result<(), <bytecode::ByteCodeSerializer as serde::Serializer>::Error> {
        self.set_attribute(element_id, attribute_id, value.serialize(bytecode::ByteCodeSerializer)?);
        Ok(())
    }
    fn get_attribute<V: for<'de> Deserialize<'de>>(&self, element_id: &str, attribute_id: &str) -> Result<Option<V>, <bytecode::ByteCode as serde::Deserializer<'_>>::Error> {
        let Some(elem) = self.get_element(element_id) else { return Ok(None) };
        let Some(attr) = elem.get(attribute_id) else { return Ok(None) };
        let Some(val) = attr.value() else { return Ok(None) };
        V::deserialize((*val).clone()).map(Some)
    }
}