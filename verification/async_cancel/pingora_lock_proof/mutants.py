"""Plants one bug at a time in the code or in the state machine, and prints what Verus says.

usage: python3 mutants.py [VERUS [WORD]]   (about 1 minute, at most 4 runs of Verus at once)
With WORD, only the bugs whose description contains it.
"""
import pathlib
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
VERUS = sys.argv[1] if len(sys.argv) > 1 else "verus"
LOOK = "Some(rx) => Some(rx.poll(cx)),"
ONLY = sys.argv[2] if len(sys.argv) > 2 else ""
MUTANTS = [
    ("unchanged", "lock.rs", "", ""),
    ("code: a writer that is cancelled leaves without opening the gate", "lock.rs",
     "            self.unlock(LockStatus::Dangling);\n", ""),
    ("code: release forgets the permit when the table has no entry", "lock.rs", "        permit.drop()\n", "        Tracked(permit.added.get().tracked_unwrap())\n"),
    ("code: unlock adds 0 permits", "lock.rs", "add_permits(10,", "add_permits(0,"),
    ("code: unlock adds the permits before it stores the status", "lock.rs",
     "        let v = reason.into();\n        atomic", "        let tracked early = self.inst.borrow().add_permits(w);\n        let v = reason.into();\n        atomic"),
    ("code: a reader whose clock ran out says that the gate is open", "lock.rs",
     "Err(_) => (WaitOutcome::AgeTimeout,", "Err(_) => (WaitOutcome::Released,"),
    ("code: a reader goes on although no permit is there", "lock.rs", "(n == 0, open)", "(false, open)"),
    ("code: a reader whose clock ran out stores `Waiting`", "lock.rs", "LockStatus::AgeTimeout.into();", "LockStatus::Waiting.into();"),
    ("model: a woken request that is cancelled keeps its permit", "live.rs",
     "            add_one(set(s, r, Reader::Left))", "            set(s, r, Reader::Left)"),
    ("model: a permit that is given back wakes nobody", "live.rs",
     "Who::GiveBack(r) => add_one(set(s, r, Reader::Passed)),", "Who::GiveBack(r) => Sys { free: s.free + 1, ..set(s, r, Reader::Passed) },"),
    ("model: the last in line is served first", "live.rs",
     "Sys { readers: s.readers.insert(s.line[0], Reader::Woken), line: s.line.drop_first(), ..s }",
     "Sys { readers: s.readers.insert(s.line.last(), Reader::Woken), line: s.line.drop_last(), ..s }"),
    ("model: the writer adds no permits", "live.rs", "..add(s, 10) }", "..add(s, 0) }"),
    ("model: the writer throws everybody out who waits", "live.rs",
     "Who::Unlock => Sys { writer: Writer::Ended, ..add(s, 10) },",
     "Who::Unlock => Sys { writer: Writer::Ended, readers: Map::new(s.readers.dom(), |r: int| Reader::Left), line: Seq::empty(), free: 10 },"),
    ("assumption: a woken request may never be run", "live.rs", "    who is Unlock || who is Run || who is GiveBack\n", "    who is Unlock || who is GiveBack\n"),
    ("assumption: a request may be stopped while it has a permit", "live.rs", "    who is Unlock || who is Run || who is GiveBack\n", "    who is Unlock || who is Run\n"),
    ("assumption: the writer may be stopped before it adds the permits", "live.rs", "    who is Unlock || who is Run || who is GiveBack\n", "    who is Run || who is GiveBack\n"),
    ("theorem: also while the writer still fetches", "live.rs",
     "        nobody_is_stopped(run),\n        !(run(t).writer is Fetching),\n        run(t).readers.dom().contains(r),\n    ensures",
     "        nobody_is_stopped(run),\n        run(t).readers.dom().contains(r),\n    ensures"),
]

def check(mutant):
    name, file, old, new = mutant
    with tempfile.TemporaryDirectory() as d:
        for f in HERE.glob("*.rs"):
            text = f.read_text()
            if f.name == file and old:
                assert text.count(old) == 1, (name, text.count(old))
                text = text.replace(old, new)
            (pathlib.Path(d) / f.name).write_text(text)
        cmd = ["nice", VERUS, "--num-threads", "1", "--crate-type=lib", "lib.rs"]
        out = subprocess.run(cmd, capture_output=True, text=True, cwd=d, timeout=300)
    text = out.stdout + out.stderr
    res = re.search(r"results:: (\d+) verified, (\d+) errors", text)
    faked = "expression has mode spec, expected mode proof" in text  # a proof was made up
    verdict = "rejected" if faked else "NOT CHECKED" if not res else "accepted" if res[2] == "0" and out.returncode == 0 else "rejected"
    why = re.findall(r"^error: (?!aborting)(.*)\n +--> (\w+\.rs):", text, re.M)
    return f"{verdict:12}{name}" + "".join(f"\n{'':14}{f}: {e}" for e, f in dict.fromkeys(why))


with ThreadPoolExecutor(4) as pool:
    for line in pool.map(check, [m for m in MUTANTS if ONLY in m[0]]):
        print(line, flush=True)
