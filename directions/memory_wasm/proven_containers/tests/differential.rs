//! Random operations on each container and on the ordinary one it replaces.
mod common;
use common::Rng;
use proven_containers::{NotRising, Rows, SparseStore, TextList};
use std::collections::BTreeMap;

const SEEDS: u64 = 500;
const STEPS: u64 = 400;

#[test]
fn text_list_is_vec_of_string() {
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let mut new = if seed % 2 == 0 { TextList::new() } else { TextList::with_capacity(10, 100) };
        let mut old: Vec<String> = Vec::new();
        for _ in 0..STEPS {
            match rng.below(10) {
                0 => new.shrink_to_fit(),
                1..=5 => {
                    let text = rng.text();
                    assert_eq!(new.push(&text), Ok(()));
                    old.push(text);
                }
                _ => {
                    let i = rng.below(old.len() as u64 + 3) as usize;
                    assert_eq!(new.get(i), old.get(i).map(String::as_str));
                }
            }
            assert_eq!(new.len(), old.len());
            assert_eq!(new.is_empty(), old.is_empty());
        }
        assert!(new.iter().eq(old.iter().map(String::as_str)));
        assert!(new.iter().rev().eq(old.iter().rev().map(String::as_str)));
        assert_eq!(new.get(usize::MAX), None);
        assert_eq!(format!("{:?}", new.clone()), format!("{old:?}"));
    }
}

#[test]
fn sparse_store_is_a_map() {
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let mut new: SparseStore<String> = if seed % 2 == 0 { SparseStore::new() } else { SparseStore::with_capacity(9) };
        let mut old: BTreeMap<u32, String> = BTreeMap::new();
        // Some runs end at the top of the key range.
        let mut next: u64 = if seed % 4 == 0 { u32::MAX as u64 - 600 } else { rng.below(3) };
        for _ in 0..STEPS {
            let probe = |rng: &mut Rng, old: &BTreeMap<u32, String>| match rng.below(3) {
                0 => old.keys().nth(rng.below(old.len() as u64 + 1) as usize).copied().unwrap_or(0),
                1 => (next.min(u32::MAX as u64) as u32).wrapping_sub(rng.below(20) as u32),
                _ => rng.next() as u32,
            };
            match rng.below(10) {
                0 => new.shrink_to_fit(),
                1..=4 if next <= u32::MAX as u64 => {
                    let value = rng.text();
                    assert_eq!(new.push(next as u32, value.clone()), Ok(()));
                    old.insert(next as u32, value);
                    next += 1 + rng.below(7);
                }
                5 => {
                    // A key that does not rise is refused and changes nothing.
                    if let Some((&last, _)) = old.iter().next_back() {
                        let key = rng.below(last as u64 + 1) as u32;
                        for key in [key, last] {
                            assert_eq!(new.push(key, "x".into()), Err(NotRising("x".into())));
                        }
                    }
                }
                6 => {
                    let key = probe(&mut rng, &old);
                    let (a, b) = (new.get_mut(key), old.get_mut(&key));
                    assert_eq!(a, b);
                    if let (Some(a), Some(b)) = (a, b) {
                        a.push('!');
                        b.push('!');
                    }
                }
                _ => {
                    let key = probe(&mut rng, &old);
                    assert_eq!(new.get(key), old.get(&key));
                }
            }
            assert_eq!(new.len(), old.len());
            assert_eq!(new.is_empty(), old.is_empty());
        }
        assert!(new.iter().eq(old.iter().map(|(k, v)| (*k, v))));
        assert_eq!(new.entry(old.len()), None);
        assert_eq!(format!("{:?}", new.clone()), format!("{old:?}"));
    }
}

#[test]
fn rows_are_vec_of_vec() {
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let mut new: Rows<String> = if seed % 2 == 0 { Rows::new() } else { Rows::with_capacity(9, 9) };
        let mut old: Vec<Vec<String>> = Vec::new();
        let mut open: Vec<String> = Vec::new();
        let mut buffer: Vec<String> = Vec::new();
        for _ in 0..STEPS {
            match rng.below(12) {
                0 => new.shrink_to_fit(),
                1..=4 => {
                    let item = rng.text();
                    assert_eq!(new.push(item.clone()), Ok(()));
                    open.push(item);
                }
                5 | 6 => {
                    new.end_row();
                    old.push(std::mem::take(&mut open));
                }
                7 => {
                    buffer.extend((0..rng.below(12)).map(|_| rng.text()));
                    open.extend(buffer.iter().cloned());
                    assert!(new.push_row(&mut buffer));
                    assert!(buffer.is_empty());
                    old.push(std::mem::take(&mut open));
                }
                _ => {
                    let i = rng.below(old.len() as u64 + 3) as usize;
                    assert_eq!(new.get(i), old.get(i).map(Vec::as_slice));
                }
            }
            assert_eq!(new.len(), old.len());
            assert_eq!(new.is_empty(), old.is_empty());
        }
        assert!(new.iter().eq(old.iter().map(Vec::as_slice)));
        assert_eq!(new.get(usize::MAX), None);
        assert_eq!(format!("{:?}", new.clone()), format!("{old:?}"));
    }
}

/// The item limit, reached with items of no size.
#[test]
fn rows_at_the_u32_limit() {
    let mut rows: Rows<()> = Rows::new();
    let mut most = vec![(); u32::MAX as usize - 1];
    assert!(rows.push_row(&mut most));
    let mut two = vec![(); 2];
    assert!(!rows.push_row(&mut two));
    assert_eq!((two.len(), rows.len()), (2, 1));
    assert_eq!(rows.push(()), Ok(()));
    assert_eq!(rows.push(()), Err(()));
    rows.end_row();
    rows.end_row();
    assert_eq!(rows.get(1).map(<[()]>::len), Some(1));
    assert_eq!(rows.get(2).map(<[()]>::len), Some(0));
}

/// The byte limit. Needs 4.3 GB, so it is ignored by default.
#[test]
#[ignore]
fn text_list_at_the_u32_limit() {
    let mut list = TextList::with_capacity(8, u32::MAX as usize);
    let chunk = "x".repeat(1 << 30);
    for _ in 0..3 {
        list.push(&chunk).unwrap();
    }
    list.push(&chunk[1..]).unwrap();
    assert!(list.push("a").is_err());
    assert_eq!(list.push(""), Ok(()));
    assert_eq!(list.len(), 5);
}
