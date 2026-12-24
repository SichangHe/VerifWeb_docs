//! Loads files with the original `ftr_parser` and the patched one, and compares all that is readable.
//! `compare run DIR` writes the test files into DIR and compares each; `compare file FILE` one file.
//! Each load runs in its own process, so panics, aborts and endless loops are compared too.
//! `compare dump orig|small bytes|path FILE` prints one dump, to look at a difference.

#[allow(dead_code)]
mod gen {
    include!(concat!(env!("OUT_DIR"), "/gen.rs"));
}
mod rich;

static SEED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Added into the workload generator's seed; 0 is the frozen workload.
fn seed() -> u64 {
    SEED.load(std::sync::atomic::Ordering::Relaxed)
}

use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeMap;
use std::hash::Hasher;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The dump of one parser. `$txs` lists a generator's transactions as owned values and checks
/// every other way of reading them.
macro_rules! dumper {
    ($m:ident, $p:ident, $txs:expr) => {
        mod $m {
            use super::*;
            use $p::types::*;

            fn state(ftr: &FTR, out: &mut dyn std::io::Write) {
                writeln!(out, "scale {:?} max {:?}", ftr.time_scale, ftr.max_timestamp).unwrap();
                let dict: BTreeMap<usize, &String> = ftr.str_dict.iter().map(|(k, v)| (k.0, v)).collect();
                writeln!(out, "dict {dict:?}").unwrap();
                let mut streams: Vec<&TxStream> = ftr.tx_streams.values().collect();
                streams.sort_by_key(|s| s.id.0);
                for s in &streams {
                    writeln!(out, "{s:?}").unwrap();
                    assert!(ftr.get_stream(s.id).unwrap() == *s);
                    if streams.iter().filter(|t| t.name == s.name).count() == 1 {
                        writeln!(out, " by name {:?}", ftr.get_stream_from_name(s.name.clone()).unwrap().id).unwrap();
                    }
                }
                let mut gens: Vec<&TxGenerator> = ftr.tx_generators.values().collect();
                gens.sort_by_key(|g| g.id.0);
                for g in &gens {
                    assert!(ftr.get_generator(g.id).unwrap() == *g);
                    if gens.iter().filter(|t| t.name == g.name).count() == 1 {
                        let a = ftr.get_generator_from_name(None, g.name.clone()).unwrap().id;
                        let b = ftr.get_generator_from_name(Some(g.stream_id), g.name.clone()).map(|g| g.id);
                        writeln!(out, "by name {a:?} {b:?}").unwrap();
                    }
                    let txs: Vec<Transaction> = ($txs)(g);
                    writeln!(out, "gen {:?} {:?} {} {}", g.id, g.stream_id, g.name, txs.len()).unwrap();
                    for t in &txs {
                        writeln!(out, " {t:?}").unwrap();
                        writeln!(out, "  {}", serde_json::to_string(t).unwrap()).unwrap();
                        for a in &t.attributes {
                            writeln!(out, "  {}", a.value()).unwrap();
                        }
                        assert!(*t == t.clone());
                    }
                    // the generator as a whole: Debug, serde, and back
                    let json = serde_json::to_string(g).unwrap();
                    writeln!(out, "{g:?}\n{json}").unwrap();
                    assert_eq!(format!("{g:#?}"), format!("{:#?}", (*g).clone()));
                    // serde_json writes a NaN or infinite float as null, which does not read back
                    match serde_json::from_str::<TxGenerator>(&json) {
                        Ok(back) => writeln!(out, "back {back:?}").unwrap(),
                        Err(e) => writeln!(out, "back error {e}").unwrap(),
                    }
                }
                for r in &ftr.tx_relations {
                    writeln!(out, "rel {r:?}").unwrap();
                }
            }

            pub fn dump(mode: &str, path: &Path, out: &mut dyn std::io::Write) {
                if mode == "bytes" {
                    match $p::parse::parse_ftr_from_bytes(std::fs::read(path).unwrap()) {
                        Ok(ftr) => state(&ftr, out),
                        Err(e) => writeln!(out, "Err {e}").unwrap(),
                    }
                    return;
                }
                let mut ftr = match $p::parse::parse_ftr(PathBuf::from(path)) {
                    Ok(ftr) => ftr,
                    Err(e) => return writeln!(out, "Err {e}").unwrap(),
                };
                state(&ftr, out);
                let mut ids: Vec<StreamId> = ftr.tx_streams.keys().copied().collect();
                ids.sort_by_key(|s| s.0);
                // all streams, then the first again (appends a second copy), then drop it and reload
                for (i, id) in ids.clone().into_iter().chain(ids.first().copied()).enumerate() {
                    let r = ftr.load_stream_into_memory(id);
                    writeln!(out, "load {i} {r:?}").unwrap();
                    state(&ftr, out);
                }
                if let Some(&id) = ids.first() {
                    ftr.drop_stream_from_memory(id);
                    state(&ftr, out);
                    writeln!(out, "reload {:?}", ftr.load_stream_into_memory(id)).unwrap();
                    state(&ftr, out);
                }
            }
        }
    };
}

fn probes(ends: impl Iterator<Item = num_bigint::BigUint>) -> Vec<num_bigint::BigUint> {
    let one = num_bigint::BigUint::from(1u8);
    ends.take(40).flat_map(|e| [e.clone(), &e + &one, e / 2u8]).collect()
}

dumper!(old, orig, |g: &TxGenerator| {
    for p in probes(g.transactions.iter().map(|t| t.get_end_time())) {
        let found = g.transactions.binary_search_by_key(&p, Transaction::get_end_time);
        println!("search {p} {found:?}");
    }
    for t in &g.transactions {
        println!("ref {} {} {} {} {}", t.get_tx_id(), t.get_gen_id(), t.get_start_time(), t.get_end_time(), t.row);
        for a in &t.attributes {
            println!("attr {} {:?} {:?} {}", a.name, a.kind, a.data_type, a.value());
        }
        println!("inc {:?} out {:?}", t.inc_relations, t.out_relations);
    }
    g.transactions.clone()
});

dumper!(new, small, |g: &TxGenerator| {
    for p in probes(g.transactions().map(|t| t.get_end_time())) {
        let found = g.binary_search_by_end_time(&p);
        println!("search {p} {found:?}");
    }
    assert!(g.transaction(g.transaction_count()).is_none());
    for (i, t) in g.transactions().enumerate() {
        assert_eq!(g.transaction(i).unwrap().get_tx_id(), t.get_tx_id());
        println!("ref {} {} {} {} {}", t.get_tx_id(), t.get_gen_id(), t.get_start_time(), t.get_end_time(), t.row());
        for a in t.attributes() {
            println!("attr {} {:?} {:?} {}", a.name(), a.kind(), a.data_type(), a.value());
        }
        println!("inc {:?} out {:?}", t.inc_relations().collect::<Vec<_>>(), t.out_relations().collect::<Vec<_>>());
    }
    g.transactions().map(|t| t.to_transaction()).collect()
});

/// How a load ended, and what it wrote as a hash and a length: full dumps are not kept.
struct Run {
    status: String,
    out: (u64, usize),
    error: bool,
}

fn load(which: &str, mode: &str, file: &Path) -> Run {
    // a large file is loaded several times over in "path" mode, which takes minutes
    let seconds = if std::fs::metadata(file).unwrap().len() > 1 << 20 { "900" } else { "100" };
    let mut child = Command::new("timeout")
        .arg(seconds)
        .arg(std::env::current_exe().unwrap())
        .args(["dump", which, mode])
        .arg(file)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdout.take().unwrap();
    let mut err_pipe = child.stderr.take().unwrap();
    let errors = std::thread::spawn(move || {
        let mut err = Vec::new();
        err_pipe.read_to_end(&mut err).unwrap();
        err
    });
    // hashed in blocks of one size, so that equal outputs give equal hashes
    let (mut hash, mut len, mut error) = (DefaultHasher::new(), 0, false);
    let mut block = Vec::with_capacity(1 << 16);
    loop {
        block.clear();
        (&mut pipe).take(1 << 16).read_to_end(&mut block).unwrap();
        if block.is_empty() {
            break;
        }
        error |= len == 0 && block.starts_with(b"Err ");
        len += block.len();
        hash.write(&block);
    }
    let status = child.wait().unwrap();
    let err = String::from_utf8_lossy(&errors.join().unwrap()).into_owned();
    Run { status: format!("{status} {err}"), out: (hash.finish(), len), error }
}

#[derive(Default)]
struct Tally {
    cases: usize,
    loaded: usize,
    errors: usize,
    panics_or_aborts: usize,
    hangs: usize,
    different: Vec<String>,
}

fn compare(file: &Path, t: &mut Tally) {
    for mode in ["bytes", "path"] {
        let (a, b) = (load("orig", mode, file), load("small", mode, file));
        t.cases += 1;
        if a.status.contains("124") {
            t.hangs += 1
        } else if !a.status.starts_with("exit status: 0") {
            t.panics_or_aborts += 1
        } else if a.error {
            t.errors += 1
        } else {
            t.loaded += 1
        }
        // a run cut off by the time limit has written an arbitrary part of its output
        if a.status != b.status || (!a.status.contains("124") && a.out != b.out) {
            t.different.push(format!("{} {mode}: {} | {}", file.display(), a.status, b.status));
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "dump" => {
            // the message only: the location differs between the two sources
            std::panic::set_hook(Box::new(|p| {
                let m = p.payload().downcast_ref::<String>().map(String::as_str);
                eprintln!("panic: {}", m.or(p.payload().downcast_ref::<&str>().copied()).unwrap_or("?"));
            }));
            // assertions and reads print to the same buffered stream
            let out = &mut std::io::stdout();
            match a[2].as_str() {
                "orig" => old::dump(&a[3], Path::new(&a[4]), out),
                _ => new::dump(&a[3], Path::new(&a[4]), out),
            }
        }
        "file" => {
            let mut t = Tally::default();
            compare(Path::new(&a[2]), &mut t);
            report(&t);
        }
        "run" => {
            let dir = PathBuf::from(&a[2]);
            std::fs::create_dir_all(&dir).unwrap();
            let mut t = Tally::default();
            let file = |name: String, bytes: &[u8]| {
                let p = dir.join(name);
                std::fs::write(&p, bytes).unwrap();
                p
            };
            // the generator of the workload, both profiles, with and without compression
            for n in [0, 10, 1000, 10_000] {
                for c in [false, true] {
                    compare(&file(format!("tlm-{n}-{c}.ftr"), &gen::tlm(n, c)), &mut t);
                    compare(&file(format!("lwtr-{n}-{c}.ftr"), &gen::lwtr(n, c)), &mut t);
                }
            }
            // other seeds, and enough transactions per generator to fill more than one segment
            for seed in 1..=4 {
                SEED.store(seed, std::sync::atomic::Ordering::Relaxed);
                compare(&file(format!("tlm-seed{seed}.ftr"), &gen::tlm(2000, false)), &mut t);
                compare(&file(format!("lwtr-seed{seed}.ftr"), &gen::lwtr(2000, false)), &mut t);
            }
            compare(&file("tlm-segments.ftr".into(), &gen::tlm(100_000, false)), &mut t);
            compare(&file("lwtr-segments.ftr".into(), &gen::lwtr(30_000, false)), &mut t);
            SEED.store(0, std::sync::atomic::Ordering::Relaxed);
            println!("workload generator done: {} cases, {} different", t.cases, t.different.len());
            for seed in 0..1500 {
                let f = file("rich.ftr".into(), &rich::rich(seed));
                let before = t.different.len();
                compare(&f, &mut t);
                if t.different.len() > before {
                    file(format!("differs-rich-{seed}.ftr"), &rich::rich(seed));
                }
            }
            println!("rich files done: {} cases, {} different", t.cases, t.different.len());
            // damaged files: cut off, or one to three bytes changed
            let mut x = 1u64;
            let mut random = |n: usize| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (x >> 33) as usize % n
            };
            let sources = [rich::rich(3), rich::rich(11), rich::rich(12), gen::tlm(20, false), gen::lwtr(30, false), gen::tlm(20, true)];
            for (s, source) in sources.iter().enumerate() {
                for i in 0..500 {
                    let mut bytes = source.clone();
                    if i < 150 {
                        bytes.truncate(random(bytes.len()));
                    } else {
                        for _ in 0..1 + random(3) {
                            let at = random(bytes.len());
                            bytes[at] = if random(2) == 0 { bytes[at] ^ (1 << random(8)) } else { random(256) as u8 };
                        }
                    }
                    let f = file("damaged.ftr".into(), &bytes);
                    let before = t.different.len();
                    compare(&f, &mut t);
                    if t.different.len() > before {
                        file(format!("differs-damaged-{s}-{i}.ftr"), &bytes);
                    }
                }
            }
            report(&t);
        }
        c => panic!("command {c}"),
    }
}

fn report(t: &Tally) {
    for d in t.different.iter().take(20) {
        println!("DIFFERENT {d}");
    }
    println!(
        "cases {} (original: loaded {}, error {}, panic or abort {}, over the time limit {}), different {}",
        t.cases, t.loaded, t.errors, t.panics_or_aborts, t.hangs, t.different.len()
    );
}
