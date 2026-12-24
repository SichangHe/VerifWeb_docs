//! A small seeded generator and realistic data, shared by the tests.
#![allow(dead_code)]

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    /// Mostly short text with some empty, long and non-ASCII ones.
    pub fn text(&mut self) -> String {
        const CHARS: &[char] = &['a', 'b', 'e', 'n', 't', ' ', '-', '7', 'é', 'ß', '中', '\u{301}', '🦀', '\0'];
        let len = match self.below(20) {
            0 => 0,
            1 => 40 + self.below(300),
            _ => 1 + self.below(16),
        };
        (0..len).map(|_| CHARS[self.below(CHARS.len() as u64) as usize]).collect()
    }
}
