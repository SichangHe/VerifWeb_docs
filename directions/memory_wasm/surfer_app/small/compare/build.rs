//! A copy of the frozen workload generator whose seed can be changed.
fn main() {
    let from = "../../harness/src/gen.rs";
    println!("cargo:rerun-if-changed={from}");
    let source = std::fs::read_to_string(from).unwrap();
    assert_eq!(source.matches("Rng(SEED)").count(), 2);
    let source = source.replace("Rng(SEED)", "Rng(SEED ^ crate::seed())").replace("//!", "//");
    std::fs::write(std::env::var("OUT_DIR").unwrap() + "/gen.rs", source).unwrap();
}
