//! Small random FTR files using what the workload generator does not: every data type,
//! 3-field relations, relations before transactions, compressed chunks, odd records.

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        (z ^ (z >> 31)) % n
    }
}

fn head(o: &mut Vec<u8>, major: u8, v: u64) {
    let m = major << 5;
    if v < 24 {
        o.push(m | v as u8)
    } else if v < 256 {
        o.extend([m | 24, v as u8])
    } else if v < 65536 {
        o.push(m | 25);
        o.extend((v as u16).to_be_bytes())
    } else {
        o.push(m | 27);
        o.extend(v.to_be_bytes())
    }
}

fn int(o: &mut Vec<u8>, v: i64) {
    if v < 0 {
        head(o, 1, !v as u64)
    } else {
        head(o, 0, v as u64)
    }
}

fn chunk(o: &mut Vec<u8>, tag: u64, params: &[u64], data: &[u8], compressed: bool) {
    head(o, 6, tag + compressed as u64);
    if compressed || !params.is_empty() {
        head(o, 4, params.len() as u64 + compressed as u64 + 1);
    }
    for &p in params {
        head(o, 0, p)
    }
    if compressed {
        head(o, 0, data.len() as u64);
        let z = lz4_flex::block::compress(data);
        head(o, 2, z.len() as u64);
        o.extend(z);
    } else {
        head(o, 2, data.len() as u64);
        o.extend(data);
    }
}

pub fn rich(seed: u64) -> Vec<u8> {
    let r = &mut Rng(seed);
    let mut o = vec![];
    head(&mut o, 6, 55799);
    o.push(0x9f);
    let mut info = vec![];
    head(&mut info, 4, 2);
    int(&mut info, [0, -4, -8, -12, -16, -20, -3][r.below(7) as usize]);
    head(&mut info, 6, 1);
    int(&mut info, 5);
    chunk(&mut o, 6, &[], &info, false);
    // some files compress some chunks
    let z = r.below(3) == 0;
    let zip = |r: &mut Rng| z && r.below(2) == 0;

    let dict = |o: &mut Vec<u8>, r: &mut Rng, entries: &[(u64, String)], c: bool| {
        let _ = r;
        let mut m = vec![];
        head(&mut m, 5, entries.len() as u64);
        for (i, s) in entries {
            head(&mut m, 0, *i);
            head(&mut m, 3, s.len() as u64);
            m.extend(s.as_bytes());
        }
        chunk(o, 8, &[], &m, c);
    };
    let words = ["", "a", "b", "é€", "read", "write", "a long string that does not fit in a few bytes at all"];
    let nstr = 4 + r.below(12);
    let entries: Vec<(u64, String)> = (0..nstr)
        .map(|i| (i, format!("{}{}", words[r.below(7) as usize], if r.below(2) == 0 { i.to_string() } else { String::new() })))
        .collect();
    let c = zip(r);
    dict(&mut o, r, &entries, c);
    let s = |r: &mut Rng| r.below(nstr);

    let nstreams = 1 + r.below(3);
    let ngens = 1 + r.below(5);
    let mut dir = vec![0x9f];
    for i in 0..nstreams {
        head(&mut dir, 6, 16);
        head(&mut dir, 4, 3);
        for v in [i, s(r), s(r)] {
            head(&mut dir, 0, v)
        }
    }
    for g in 0..ngens {
        head(&mut dir, 6, 17);
        head(&mut dir, 4, 3);
        // now and then an id twice
        let id = if r.below(20) == 0 { 0 } else { g };
        for v in [10 + id, s(r), r.below(nstreams)] {
            head(&mut dir, 0, v)
        }
    }
    dir.push(0xff);
    let c = zip(r);
    chunk(&mut o, 10, &[], &dir, c);

    let unique_ids = r.below(3) != 0;
    let mut next_id = 1;
    let mut time = 0i64;
    for _ in 0..1 + r.below(8) {
        match r.below(8) {
            // a block of relations
            0 | 1 => {
                let mut m = vec![0x9f];
                for _ in 0..r.below(12) {
                    // 3-field relations search the generators in hash order: only with unique ids
                    let len = if unique_ids && r.below(3) == 0 { 3 } else { 5 };
                    head(&mut m, 4, len);
                    for v in [s(r), r.below(next_id + 3), r.below(next_id + 3)] {
                        head(&mut m, 0, v)
                    }
                    if len == 5 {
                        head(&mut m, 0, r.below(4));
                        head(&mut m, 0, r.below(4));
                    }
                }
                m.push(0xff);
                let c = zip(r);
                chunk(&mut o, 14, &[], &m, c);
            }
            // dictionary entries, some overwriting
            2 => {
                let e: Vec<(u64, String)> = (0..1 + r.below(3)).map(|_| (s(r), format!("new{}", r.below(100)))).collect();
                let c = zip(r);
                dict(&mut o, r, &e, c);
            }
            // a block of transactions
            _ => {
                let mut m = vec![0x9f];
                for _ in 0..r.below(20) {
                    let nattr = if r.below(10) == 0 { 30 } else { r.below(5) };
                    let events = match r.below(30) {
                        0 => 0,
                        1 => 2,
                        _ => 1,
                    };
                    head(&mut m, 4, nattr + events);
                    let event_at = if r.below(8) == 0 { r.below(nattr + 1) } else { 0 };
                    for a in 0..=nattr {
                        if a == event_at {
                            for _ in 0..events {
                                head(&mut m, 6, 6);
                                head(&mut m, 4, 4);
                                let id = if unique_ids || r.below(2) == 0 { next_id } else { r.below(next_id + 1) };
                                next_id += 1;
                                let gen = if r.below(20) == 0 { 99 } else { 10 + r.below(ngens) };
                                let start = if r.below(50) == 0 { -5 } else { time };
                                time += r.below(4) as i64;
                                for v in [id as i64, gen as i64, start, start + r.below(12) as i64 - 1] {
                                    int(&mut m, v)
                                }
                            }
                        }
                        if a == nattr {
                            break;
                        }
                        head(&mut m, 6, 7 + r.below(3));
                        head(&mut m, 4, 3);
                        head(&mut m, 0, s(r));
                        let t = r.below(13);
                        head(&mut m, 0, t);
                        match t {
                            0 => m.push(0xf4 + r.below(2) as u8),
                            1 | 5 | 6 | 10 => head(&mut m, 0, s(r)),
                            4 | 7 | 8 => {
                                m.push(0xfa);
                                m.extend((r.below(1000) as f32 / 7.0 - 50.0).to_be_bytes());
                            }
                            12 => {}
                            _ => int(&mut m, [0, 1, -1, 1000, i64::MAX, i64::MIN][r.below(6) as usize]),
                        }
                    }
                }
                m.push(0xff);
                let c = zip(r);
                let stream = r.below(nstreams);
                chunk(&mut o, 12, &[stream, 0, time as u64 + r.below(100)], &m, c);
            }
        }
    }
    o.push(0xff);
    o
}
