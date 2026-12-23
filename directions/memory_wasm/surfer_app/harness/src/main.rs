//! `harness gen tlm|lwtr N FILE [compressed]` writes a workload file; `harness mem FILE` loads it and prints a JSON line.
use harness::{gen, measure};

#[global_allocator]
static A: measure::Counting = measure::Counting;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "gen" => {
            let n = a[3].parse().expect("N");
            let c = a.get(5).is_some_and(|c| c == "compressed");
            let f = match a[2].as_str() {
                "tlm" => gen::tlm(n, c),
                "lwtr" => gen::lwtr(n, c),
                p => panic!("profile {p}"),
            };
            std::fs::write(&a[4], f).expect("write");
        }
        "mem" => {
            let bytes = std::fs::read(&a[2]).expect("read");
            let size = bytes.len();
            let start = std::time::Instant::now();
            let m = measure::measure(bytes);
            let fields: Vec<String> = measure::NAMES.iter().zip(m).map(|(k, v)| format!("\"{k}\":{v}")).collect();
            println!("{{\"file_bytes\":{size},\"load_and_free_s\":{:.2},{}}}", start.elapsed().as_secs_f64(), fields.join(","));
        }
        c => panic!("command {c}"),
    }
}
