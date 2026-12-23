//! FTR files the way MINRES's writer (LWTR4SC d02dcb2, src/ftr/ftr_writer.h) lays them out.
//! Workload rules: see ../../README.md. Frozen: changing this file changes the workload.
use std::collections::HashMap;

pub const SEED: u64 = 20261223;

struct Rng(u64);
impl Rng {
    /// splitmix64
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// CBOR head with the writer's size boundaries (`< u8::MAX`, `< u16::MAX`, ...).
fn head(o: &mut Vec<u8>, major: u8, v: u64) {
    let m = major << 5;
    if v < 24 {
        o.push(m | v as u8)
    } else if v < u8::MAX as u64 {
        o.extend([m | 24, v as u8])
    } else if v < u16::MAX as u64 {
        o.push(m | 25);
        o.extend((v as u16).to_be_bytes())
    } else if v < u32::MAX as u64 {
        o.push(m | 26);
        o.extend((v as u32).to_be_bytes())
    } else {
        o.push(m | 27);
        o.extend(v.to_be_bytes())
    }
}
fn uint(o: &mut Vec<u8>, v: u64) {
    head(o, 0, v)
}
fn array(o: &mut Vec<u8>, n: u64) {
    head(o, 4, n)
}
fn tag(o: &mut Vec<u8>, t: u64) {
    head(o, 6, t)
}

const MAX_BUF: usize = 1 << 16;

#[derive(Default)]
struct Writer {
    out: Vec<u8>,
    dict: Vec<String>,
    lut: HashMap<String, u64>,
    flushed: usize,
    dir: Vec<u8>,
    blocks: Vec<(u64, Vec<u8>, u64, u64)>, // stream, content, start, end
    rel: Vec<u8>,
    compressed: bool,
}

#[derive(Clone, Copy)]
enum V {
    Bool(bool),
    U(u64),
    Str(&'static str),
    Time(u64),
}
const BEGIN: u64 = 0;
const RECORD: u64 = 1;
const END: u64 = 2;

struct Tx {
    id: u64,
    gen: u64,
    start: u64,
    end: u64,
    attrs: Vec<u8>,
    n: u64,
}

impl Writer {
    fn new(compressed: bool) -> Self {
        let mut w = Writer { compressed, ..Writer::default() };
        w.dict.push(String::new());
        tag(&mut w.out, 55799);
        w.out.push(0x9f);
        let mut info = vec![];
        array(&mut info, 2);
        info.push(0x20 | 11); // timescale -12
        tag(&mut info, 1);
        uint(&mut info, 1_798_000_000);
        tag(&mut w.out, 6);
        head(&mut w.out, 2, info.len() as u64);
        w.out.extend(info);
        w
    }
    fn key(&mut self, s: &str) -> u64 {
        if let Some(&k) = self.lut.get(s) {
            return k;
        }
        let k = self.dict.len() as u64;
        self.dict.push(s.into());
        self.lut.insert(s.into(), k);
        k
    }
    /// chunk type 1..=4. The workload is uncompressed (LWTR4SC `tx_ftr_init(false)`, SCC file type LWFTR):
    /// ftr_parser 0.3.0 cannot load compressed transaction blocks from bytes, which is how the browser loads.
    fn chunk(&mut self, kind: u64, data: &[u8], params: &[u64]) {
        let c = self.compressed;
        tag(&mut self.out, 6 + kind * 2 + c as u64);
        if c || !params.is_empty() {
            array(&mut self.out, params.len() as u64 + c as u64 + 1);
        }
        for &p in params {
            uint(&mut self.out, p)
        }
        if c {
            uint(&mut self.out, data.len() as u64);
            let z = lz4_flex::block::compress(data);
            head(&mut self.out, 2, z.len() as u64);
            self.out.extend(z);
        } else {
            head(&mut self.out, 2, data.len() as u64);
            self.out.extend(data);
        }
    }
    fn flush_dict(&mut self) {
        if self.flushed == self.dict.len() {
            return;
        }
        let mut m = vec![];
        head(&mut m, 5, (self.dict.len() - self.flushed) as u64);
        for i in self.flushed..self.dict.len() {
            uint(&mut m, i as u64);
            head(&mut m, 3, self.dict[i].len() as u64);
            m.extend(self.dict[i].as_bytes());
        }
        self.flushed = self.dict.len();
        self.chunk(1, &m, &[]);
    }
    fn flush_dir(&mut self) {
        if self.dir.is_empty() {
            return;
        }
        self.flush_dict();
        let mut d = std::mem::take(&mut self.dir);
        d.push(0xff);
        self.chunk(2, &d, &[]);
    }
    fn dir_entry(&mut self, t: u64, id: u64, name: &str, third: u64) {
        if self.dir.is_empty() {
            self.dir.push(0x9f);
        }
        let name = self.key(name);
        tag(&mut self.dir, t);
        array(&mut self.dir, 3);
        for v in [id, name, third] {
            uint(&mut self.dir, v)
        }
    }
    fn stream(&mut self, id: u64, name: &str, kind: &str) {
        let k = self.key(kind);
        self.dir_entry(16, id, name, k);
        self.blocks.push((id, vec![], u64::MAX, 0));
    }
    fn generator(&mut self, id: u64, name: &str, stream: u64) {
        self.dir_entry(17, id, name, stream);
    }
    fn begin(&mut self, id: u64, gen: u64, start: u64) -> Tx {
        self.flush_dir();
        Tx { id, gen, start, end: 0, attrs: vec![], n: 0 }
    }
    fn attr(&mut self, t: &mut Tx, ev: u64, name: &str, v: V) {
        let name = self.key(name);
        let sval = if let V::Str(s) = v { self.key(s) } else { 0 };
        tag(&mut t.attrs, 7 + ev);
        array(&mut t.attrs, 3);
        uint(&mut t.attrs, name);
        match v {
            V::Bool(b) => {
                uint(&mut t.attrs, 0);
                t.attrs.push(if b { 0xf5 } else { 0xf4 })
            }
            V::U(x) => {
                uint(&mut t.attrs, 3);
                uint(&mut t.attrs, x)
            }
            V::Str(_) => {
                uint(&mut t.attrs, 10);
                uint(&mut t.attrs, sval)
            }
            V::Time(x) => {
                uint(&mut t.attrs, 11);
                uint(&mut t.attrs, x)
            }
        }
        t.n += 1;
    }
    fn end(&mut self, stream: u64, t: Tx) {
        let i = self.blocks.iter().position(|b| b.0 == stream).unwrap();
        let b = &mut self.blocks[i];
        if b.1.is_empty() {
            b.1.push(0x9f);
        }
        let o = &mut b.1;
        array(o, t.n + 1);
        tag(o, 6);
        array(o, 4);
        for v in [t.id, t.gen, t.start, t.end] {
            uint(o, v)
        }
        o.extend(t.attrs);
        b.2 = b.2.min(t.start);
        b.3 = b.3.max(t.end);
        if o.len() > MAX_BUF {
            self.flush_block(i);
        }
    }
    fn flush_block(&mut self, i: usize) {
        if self.blocks[i].1.is_empty() {
            return;
        }
        self.flush_dict();
        let mut d = std::mem::take(&mut self.blocks[i].1);
        d.push(0xff);
        let (s, a, e) = (self.blocks[i].0, self.blocks[i].2, self.blocks[i].3);
        self.chunk(3, &d, &[s, a, e]);
    }
    fn flush_rel(&mut self) {
        if self.rel.is_empty() {
            return;
        }
        self.flush_dict();
        let mut d = std::mem::take(&mut self.rel);
        d.push(0xff);
        self.chunk(4, &d, &[]);
    }
    /// from = (stream, tx), to = (stream, tx)
    fn relate(&mut self, name: &str, from: (u64, u64), to: (u64, u64)) {
        if self.rel.is_empty() {
            self.rel.push(0x9f);
        }
        let n = self.key(name);
        array(&mut self.rel, 5);
        for v in [n, from.1, to.1, from.0, to.0] {
            uint(&mut self.rel, v)
        }
        if self.rel.len() > MAX_BUF {
            self.flush_rel();
        }
    }
    fn finish(mut self) -> Vec<u8> {
        self.flush_dict();
        self.flush_dir();
        for i in 0..self.blocks.len() {
            self.flush_block(i)
        }
        self.flush_rel();
        self.out.push(0xff);
        self.out
    }
}

/// Primary workload: what SCC's TLM-2.0 socket recorder writes for blocking transports
/// (SystemC-Components d7ae92a, scc/lwtr/tlm2_lwtr.h b_transport and lwtr4tlm2.h). 4 sockets.
pub fn tlm(n: usize, compressed: bool) -> Vec<u8> {
    let mut r = Rng(SEED);
    let mut w = Writer::new(compressed);
    let mut id = 0; // LWTR shares one counter for streams and generators
    let mut sockets = vec![];
    for s in 0..4 {
        let mut ids = [[0u64; 4]; 2]; // [untimed, timed][stream, read, write, ignore]
        for (timed, row) in ids.iter_mut().enumerate() {
            let (suf, kind) = if timed == 0 { ("_bl", "[TLM][base-protocol][b]") } else { ("_bl_timed", "[TLM][base-protocol][b][timed]") };
            for v in row.iter_mut() {
                id += 1;
                *v = id;
            }
            w.stream(row[0], &format!("top.initiator{s}.rec{suf}"), kind);
            for (g, name) in ["read", "write", "ignore"].iter().enumerate() {
                w.generator(row[g + 1], name, row[0]);
            }
        }
        sockets.push(ids);
    }
    let (mut tx, mut time) = (0u64, [0u64; 4]);
    for i in 0..n / 2 {
        let s = i % 4;
        let [u, t] = sockets[s];
        let write = r.below(2) == 1;
        let g = 1 + write as usize;
        let address = 0x8000_0000 + r.below(1 << 22) * 4;
        let data = r.next() & 0xffff_ffff;
        let ok = r.below(1000) != 0;
        let delay = 10_000 * (1 + r.below(10)); // ps
        let start = time[s];
        let ret = start + 10_000; // the target waits 10 ns inside b_transport
        time[s] = ret + delay + 10_000 * r.below(5);
        tx += 2;
        let mut h = w.begin(tx - 1, u[g], start);
        w.attr(&mut h, BEGIN, "start_delay", V::Time(0));
        let mut ht = w.begin(tx, t[g], start);
        w.relate("PARENT_CHILD", (u[0], tx - 1), (t[0], tx));
        let trans: [(&str, V); 9] = [
            ("trans.command", V::Str(if write { "tlm::TLM_WRITE_COMMAND" } else { "tlm::TLM_READ_COMMAND" })),
            ("trans.address", V::U(address)),
            ("trans.data_length", V::U(4)),
            ("trans.data", V::U(data)),
            ("trans.response_status", V::Str(if ok { "tlm::TLM_OK_RESPONSE" } else { "tlm::TLM_ADDRESS_ERROR_RESPONSE" })),
            ("trans.streaming_width", V::U(4)),
            ("trans.byte_enable_length", V::U(0)),
            ("trans.dmi_allowed", V::Bool(false)),
            ("trans.gp_option", V::Str("tlm::TLM_MIN_PAYLOAD")),
        ];
        for (name, v) in trans {
            w.attr(&mut h, RECORD, name, v);
        }
        h.end = ret;
        w.attr(&mut h, END, "end_delay", V::Time(delay));
        w.end(u[0], h);
        for (name, v) in trans {
            w.attr(&mut ht, RECORD, name, v);
        }
        ht.end = ret + delay;
        w.end(t[0], ht);
    }
    w.finish()
}

/// Lighter workload for sensitivity: the calls in LWTR4SC's example/lwtr_example.cpp
/// (parent read/write, one address child, one data child).
pub fn lwtr(n: usize, compressed: bool) -> Vec<u8> {
    let mut r = Rng(SEED);
    let mut w = Writer::new(compressed);
    // streams 1..3, generators 4..8 in the example's construction order
    for (i, name) in ["pipelined_stream", "addr_stream", "data_stream"].iter().enumerate() {
        w.stream(i as u64 + 1, &format!("tr.{name}"), "transactor");
    }
    for (id, name, s) in [(4, "read", 1), (5, "write", 1), (6, "addr", 2), (7, "rdata", 3), (8, "wdata", 3)] {
        w.generator(id, name, s);
    }
    let (mut tx, mut time) = (0u64, 0u64);
    for _ in 0..n / 3 {
        let write = r.below(2) == 1;
        let (addr, data) = (r.below(256), r.below(256));
        let t1 = time + 20_000 * (1 + r.below(10));
        let t2 = t1 + 20_000 * (1 + r.below(10));
        let (p, a, d) = (tx + 1, tx + 2, tx + 3);
        tx += 3;
        let mut h = w.begin(p, if write { 5 } else { 4 }, time);
        if write {
            w.attr(&mut h, BEGIN, "wr.addr", V::U(addr));
            w.attr(&mut h, BEGIN, "wr.data", V::U(data));
        } else {
            w.attr(&mut h, BEGIN, "addr", V::U(addr));
        }
        w.attr(&mut h, RECORD, "data_size", V::U(8));
        let mut h1 = w.begin(a, 6, time);
        w.attr(&mut h1, BEGIN, "addr", V::U(addr));
        w.relate("addr_phase", (1, p), (2, a));
        h1.end = t1;
        w.end(2, h1);
        let mut h2 = w.begin(d, if write { 8 } else { 7 }, t1);
        if write {
            w.attr(&mut h2, BEGIN, "data", V::U(data));
        }
        w.relate("data_phase", (1, p), (3, d));
        h2.end = t2;
        h.end = t2;
        if !write {
            w.attr(&mut h2, END, "data", V::U(data));
            w.attr(&mut h, END, "data", V::U(data));
        }
        w.end(3, h2);
        w.end(1, h);
        time = t2;
    }
    w.finish()
}
