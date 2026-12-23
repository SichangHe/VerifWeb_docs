//! Text kept in a byte code and decoded on each read: the 15 commonest bytes take 4 bits, any other byte 12.
//! The table affects only the size: decoding returns the input for every table.
//! The code itself is in `packed_core.rs`, verified with Verus; this file is its `serde` and `Debug` glue.
pub use crate::packed_core::Packed;
use serde::de::{Deserialize, Deserializer, Visitor};

impl<'de> Deserialize<'de> for Packed {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Text;
        impl Visitor<'_> for Text {
            type Value = Packed;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a string")
            }
            fn visit_str<E>(self, v: &str) -> Result<Packed, E> {
                Ok(Packed::new(v))
            }
        }
        d.deserialize_str(Text)
    }
}

impl std::fmt::Debug for Packed {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.decode().fmt(f)
    }
}
