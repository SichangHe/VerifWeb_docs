#!/usr/bin/env python3
"""Plants one bug at a time in a copy of the crate and expects Verus to reject it.

(authored by agents)  Run as: CARGO_TARGET_DIR=... python3 -I planted_bugs.py
"""

import pathlib
import shutil
import subprocess
import sys
import tempfile

BUGS = [
    ("text_list", "get starts every text at 0", "self.ends[i - 1] as usize };", "0 };"),
    ("text_list", "push records where the text starts", "ends.push(end);", "ends.push(used as u32);"),
    ("text_list", "a text that exactly fits is refused", "if more > u32::MAX", "if more >= u32::MAX"),
    ("sparse", "an equal key is accepted", "self.keys[n - 1] >= key", "self.keys[n - 1] > key"),
    ("sparse", "search drops a candidate", "high = middle;", "high = if middle > low { middle - 1 } else { middle };"),
    ("sparse", "get returns the first value", "Some(&self.values[i])", "Some(&self.values[0])"),
    ("rows", "get starts every row at 0", "self.ends[i - 1] as usize };", "0 };"),
    ("rows", "push_row leaves the row open", "self.end_row();\n        true", "true"),
    ("rows", "push goes one past the limit", "self.items.len() >= u32::MAX as usize", "self.items.len() > u32::MAX as usize"),
]

here = pathlib.Path(__file__).resolve().parent
failures = 0
with tempfile.TemporaryDirectory() as scratch:
    crate = pathlib.Path(scratch) / "crate"
    shutil.copytree(here, crate)
    for module, what, old, new in [(None, "no bug", "", "")] + BUGS:
        if module:
            source = crate / "src" / f"{module}.rs"
            original = source.read_text()
            assert original.count(old) == 1, (module, what, original.count(old))
            source.write_text(original.replace(old, new))
        run = subprocess.run(["timeout", "600", str(crate / "verify.sh")], capture_output=True, text=True)
        output = run.stdout + run.stderr
        results = [line for line in output.splitlines() if line.startswith("verification results::")]
        errors = [line for line in output.splitlines() if line.startswith("error")]
        if module:
            source.write_text(original)
            # Rejected by the proof, not by the Rust compiler or a timeout.
            ok = run.returncode not in (0, 124) and bool(results) and not results[-1].endswith(" 0 errors")
        else:
            ok = run.returncode == 0
        failures += not ok
        verdict = ("rejected" if module else "verifies") if ok else "UNEXPECTED"
        print(f"{verdict}: {module or ''} {what}: {results[-1] if results else ''}; {errors[:1]}", flush=True)
        if not ok:
            print(output[-6000:])
            if not module:
                break
sys.exit(failures != 0)
