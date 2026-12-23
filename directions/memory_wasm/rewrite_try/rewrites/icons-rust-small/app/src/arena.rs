//! Strings that are written once while loading and then only read, packed end to end in large chunks.
//! A string takes its bytes and nothing else: no allocator header, rounding or spare capacity.
use serde::de::{Deserialize, DeserializeSeed, Deserializer, SeqAccess, Visitor};
use std::cell::Cell;

/// An alias, so that `serde` does not try to borrow the string from its input.
pub type Str = &'static str;

const CHUNK: usize = 1 << 16;

thread_local!(static FREE: Cell<&'static mut [u8]> = Cell::new(&mut []));

/// Copies `bytes` into the arena. The copy is never freed.
pub fn bytes(bytes: &[u8]) -> &'static [u8] {
    if bytes.len() > CHUNK / 16 {
        return Box::leak(bytes.into());
    }
    FREE.with(|free| {
        let mut space = free.take();
        if space.len() < bytes.len() {
            space = Box::leak(vec![0; CHUNK].into_boxed_slice());
        }
        let (head, tail) = space.split_at_mut(bytes.len());
        head.copy_from_slice(bytes);
        free.set(tail);
        head
    })
}

pub fn alloc(text: &str) -> Str {
    std::str::from_utf8(bytes(text.as_bytes())).expect("copied from a str")
}

struct Seed;

impl<'de> DeserializeSeed<'de> for Seed {
    type Value = Str;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Str, D::Error> {
        d.deserialize_str(Seed)
    }
}

impl Visitor<'_> for Seed {
    type Value = Str;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a string")
    }
    fn visit_str<E>(self, v: &str) -> Result<Str, E> {
        Ok(alloc(v))
    }
}

pub fn string<'de, D: Deserializer<'de>>(d: D) -> Result<Str, D::Error> {
    Seed.deserialize(d)
}

pub fn option<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Str>, D::Error> {
    Ok(Option::<String>::deserialize(d)?.map(|s| alloc(&s)))
}

pub fn list<'de, D: Deserializer<'de>>(d: D) -> Result<Box<[Str]>, D::Error> {
    struct List;
    impl<'de> Visitor<'de> for List {
        type Value = Box<[Str]>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a sequence")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut out = Vec::new();
            while let Some(s) = seq.next_element_seed(Seed)? {
                out.push(s);
            }
            Ok(out.into_boxed_slice())
        }
    }
    d.deserialize_seq(List)
}
