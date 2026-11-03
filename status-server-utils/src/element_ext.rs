use crate::{Status, ONLINE_ATTRIBUTE_ID};

/// Extension trait for [`base::Element`]s.
pub trait ElementExt {
    /// Retrieves the online status (if it exists)
    #[must_use]
    fn online_status(&self) -> Option<Status>;
}
impl ElementExt for base::Element {
    fn online_status(&self) -> Option<Status> {
        use bytecode::ByteCode;
        use serde::Deserialize;

        let val = self.get(ONLINE_ATTRIBUTE_ID)?
            .value()?;
        // check that it's decently cheap to clone the value.
        if !matches!(&*val,
            ByteCode::Bool(_) |
            ByteCode::Char(_) |
            ByteCode::U8(_) | ByteCode::U16(_) | ByteCode::U32(_) | ByteCode::U64(_) | ByteCode::U128(_) |
            ByteCode::I8(_) | ByteCode::I16(_) | ByteCode::I32(_) | ByteCode::I64(_) | ByteCode::I128(_) |
            ByteCode::F32(_) | ByteCode::F64(_) |
            ByteCode::String(_) |
            ByteCode::Bytes(_)
        ) && !matches!(&*val, ByteCode::Enum(_, _, dat) if matches!(&**dat, ByteCode::Unit)) {
            return None;
        }
        Status::deserialize((*val).clone())
            .ok()
    }
}
