//! Text kept in a byte code and decoded on each read: the 15 commonest bytes take 4 bits, any other byte 12.
//! The table affects only the size: decoding returns the input for every table.
use crate::arena;
use serde::de::{Deserialize, Deserializer, Visitor};

/// Chosen from a profile of this field: the commonest bytes of the sample data.
const COMMON: &[u8; 15] = b".102- 3456789ca";
const ESCAPE: u8 = 15;

#[derive(Clone, Copy)]
pub struct Packed {
    code: &'static [u8],
    /// Length of the decoded text in bytes.
    len: u32,
}

impl Packed {
    pub fn new(text: &str) -> Self {
        let mut code = Vec::with_capacity(text.len());
        let mut half = None;
        let mut put = |nibble: u8| match half.take() {
            None => half = Some(nibble),
            Some(high) => code.push(high << 4 | nibble),
        };
        for &b in text.as_bytes() {
            match COMMON.iter().position(|&c| c == b) {
                Some(i) => put(i as u8),
                None => {
                    put(ESCAPE);
                    put(b >> 4);
                    put(b & 15);
                }
            }
        }
        if let Some(high) = half {
            code.push(high << 4);
        }
        Packed { code: arena::bytes(&code), len: text.len() as u32 }
    }

    pub fn decode(&self) -> String {
        let mut nibbles = self.code.iter().flat_map(|&b| [b >> 4, b & 15]);
        let mut next = || nibbles.next().expect("whole code");
        let mut out = Vec::with_capacity(self.len as usize);
        for _ in 0..self.len {
            let n = next();
            out.push(if n == ESCAPE { next() << 4 | next() } else { COMMON[n as usize] });
        }
        String::from_utf8(out).expect("encoded from a str")
    }
}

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
