//! Runs what the proofs assume about std: our three specifications, and the
//! vstd ones (assumed there, not proven) that the containers lean on.
mod common;
use common::Rng;

#[test]
fn ours() {
    let mut rng = Rng::new(1);
    for _ in 0..20_000 {
        let text = rng.text();
        // String::with_capacity gives an empty string, whatever the capacity.
        assert_eq!(String::with_capacity(rng.below(100) as usize), "");
        // String::shrink_to_fit and Vec::shrink_to_fit keep the contents.
        let mut s = String::with_capacity(rng.below(100) as usize);
        s.push_str(&text);
        s.shrink_to_fit();
        assert_eq!(s, text);
        let mut v = Vec::with_capacity(rng.below(100) as usize);
        v.extend(text.chars());
        v.shrink_to_fit();
        assert!(v.into_iter().eq(text.chars()));
    }
}

#[test]
fn vstd_str_and_string() {
    let mut rng = Rng::new(2);
    for _ in 0..20_000 {
        let (a, b) = (rng.text(), rng.text());
        // push_str appends; len counts UTF-8 bytes; as_str is the same text.
        let mut s = a.clone();
        s.push_str(&b);
        assert!(s.chars().eq(a.chars().chain(b.chars())));
        assert_eq!(s.as_str().len(), s.chars().map(char::len_utf8).sum::<usize>());
        assert_eq!(String::new(), "");
        // &s[i..j] between character boundaries is those bytes.
        let cuts: Vec<usize> = (0..=s.len()).filter(|&i| s.is_char_boundary(i)).collect();
        let x = cuts[rng.below(cuts.len() as u64) as usize];
        let y = cuts[rng.below(cuts.len() as u64) as usize];
        let (i, j) = (x.min(y), x.max(y));
        assert_eq!(&s.as_str()[i..j].as_bytes(), &&s.as_bytes()[i..j]);
    }
}

#[test]
fn vstd_vec_and_mem() {
    let mut rng = Rng::new(3);
    for _ in 0..20_000 {
        let mut a: Vec<u64> = (0..rng.below(20)).map(|_| rng.next()).collect();
        let mut b: Vec<u64> = (0..rng.below(20)).map(|_| rng.next()).collect();
        let (old_a, old_b) = (a.clone(), b.clone());
        std::mem::swap(&mut a, &mut b);
        assert_eq!((&a, &b), (&old_b, &old_a));
        a.append(&mut b);
        assert!(b.is_empty());
        assert!(a.iter().eq(old_b.iter().chain(&old_a)));
        let i = rng.below(a.len() as u64 + 1) as usize;
        let j = i + rng.below((a.len() - i) as u64 + 1) as usize;
        assert!(vstd::slice::slice_subrange(a.as_slice(), i, j).iter().eq(a.iter().skip(i).take(j - i)));
        let n = a.len();
        a.push(7);
        assert_eq!((a.len(), a[n]), (n + 1, 7));
    }
}
