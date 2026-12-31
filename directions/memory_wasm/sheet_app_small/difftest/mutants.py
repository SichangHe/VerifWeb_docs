"""python3 -I mutants.py OUT [SEEDS STEPS]: plants one bug at a time in OUT/new (made by run.sh OUT) and expects
the differential test to report a difference."""
import os, subprocess, sys

out = os.path.abspath(sys.argv[1])
seeds, steps = (sys.argv[2], sys.argv[3]) if len(sys.argv) > 3 else ("400", "60")
here = os.path.dirname(os.path.abspath(__file__))
target = os.environ.get("CARGO_TARGET_DIR", out + "/target")
MUTANTS = [
    ("paste: old cells are read in the wrong order", "user_model/old_cells.rs", "self.cells.reverse();", ""),
    ("diffs: what a cell held is dropped", "user_model/packed_list.rs", "old: old.clone(),", "old: None,"),
    ("rows: any cell can be popped, not only the last", "sheet_data/packed_row.rs", "if index + 1 != self.cells.len() {", "if index >= self.cells.len() {"),
    ("strings: growing the table loses its last slot", "string_index.rs", "while i < prior.len()", "while i + 1 < prior.len()"),
]
failed = 0
for name, file, old, new in MUTANTS:
    path = f"{out}/new/base/src/{file}"
    source = open(path).read()
    assert source.count(old) == 1, (name, source.count(old))
    text = source.replace(old, new)
    try:
        open(path, "w").write(text)
        subprocess.run(["cargo", "build", "-q", "--release"], cwd=out + "/diff", check=True, env={**os.environ, "CARGO_TARGET_DIR": target})
        r = subprocess.run([target + "/release/difftest", "0", seeds, steps], capture_output=True, text=True, timeout=600)
        first = next((l for l in r.stdout.splitlines() if l.startswith("DIFF")), None)
        print(f"{'caught' if first else 'MISSED'}: {name}: {(first or r.stdout.strip())[:220]}")
        failed += first is None
    finally:
        open(path, "w").write(source)
sys.exit(failed)
