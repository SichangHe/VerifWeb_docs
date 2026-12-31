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
ADD = "        (self.lock.add_permits(10, Tracked(open)), Tracked(s))\n"
DONE = "        (status, Ghost(outcome), Tracked(waited), heard)\n"
SLEEP = "        match timeout_acquire(duration, &core.lock, Tracked(h)) {\n"
ONLY = sys.argv[2] if len(sys.argv) > 2 else ""
# What switches a check off, or is believed without proof. Verus accepts all of it, so it is counted:
# the trusted files may have as much as they have now, the proven files nothing. A comment inside could hide such a word, so none may
# stand right after it, and `/* */` nowhere.
# A release build leaves `debug_assert!` out, and `macro_rules!` and `include!` bring code that is not read here.
UNCHECKED = r"\bassume\w*\s*\(|\bassume_\w+|\bverus_builtin\b|\bcfg\w*|\badmit\s*\(|\baxiom fn\b|\bexternal\w*|exec_allows_no_decreases|no_verify|/\*|\b(?:assume\w*|admit|axiom)\s*//|\bdebug_assert\w*|\bmacro_rules\b|\binclude\w*\s*!"
TRUSTED = {'outside.rs': 20}
MUTANTS = [
    ("unchanged", "lock.rs", "", ""),
    ("code: a writer that is cancelled leaves without opening the gate", "lock.rs",
     "            self.unlock(LockStatus::Dangling);\n", ""),
    ("code: release forgets the permit when the table has no entry", "lock.rs", "        permit.drop()\n",
     "        (Tracked(permit.added.get().tracked_unwrap()), Tracked(permit.stored.get().tracked_unwrap()))\n"),
    ("code: unlock adds 0 permits", "lock.rs", "add_permits(10,", "add_permits(0,"),
    ("code: unlock adds the permits before it stores the status", "lock.rs",
     "        let v = reason.into();\n        let tracked s;", "        let tracked early = self.inst.borrow().add_permits(w);\n        let v = reason.into();\n        let tracked s;"),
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
    # ---- found by review: another semaphore, a waiter that does not wait or keeps the permit, another reason ----
    ("the writer opens a second semaphore of this gate that nobody waits on", "lock.rs", ADD,
     "        let tracked (_, _, _, _, _, _, _, Tracked(t2)) = Gate::Instance::initialize();\n"
     "        let other = Semaphore::new(0, Tracked(t2.tracked_unwrap()));\n        (other.add_permits(10, Tracked(open)), Tracked(s))\n"),
    ("readers sleep on a second semaphore that nobody opens", "lock.rs", SLEEP,
     "        let tracked (_, _, _, _, _, _, _, Tracked(t2)) = Gate::Instance::initialize();\n"
     "        let other = Semaphore::new(0, Tracked(t2.tracked_unwrap()));\n        match timeout_acquire(duration, &other, Tracked(h)) {\n"),
    ("a reader does not wait: its top function says `Done` at once", "lock.rs",
     "let (outcome, Tracked(waited)) = self.wait_inner(Tracked(h));\n        let (status, heard) = self.lock_status(Tracked(Some(&waited.told)));",
     "let outcome = WaitOutcome::AgeTimeout;\n        let Tracked(waited) = self.0.store_age_timeout();\n        let (status, heard) = (LockStatus::Done, self.lock_status(Tracked(Some(&waited.told))).1);"),
    ("a reader does not wait: it gives up before the time ran out", "lock.rs",
     "        Self::writer_done(&self.0, duration, Tracked(h))\n",
     "        (WaitOutcome::AgeTimeout, self.0.store_age_timeout())\n"),
    ("a reader keeps its permit and takes a second one to give back", "lock.rs",
     "                let Tracked(o) = permit.give_back(Tracked(h));\n",
     "                let _keep = core::mem::ManuallyDrop::new(permit);\n"
     "                let Some(again) = core.age.left() else { return (WaitOutcome::AgeTimeout, core.store_age_timeout()); };\n"
     "                let second = match timeout_acquire(again, &core.lock, Tracked(h)) {\n"
     "                    Ok(p) => p,\n                    Err(_) => return (WaitOutcome::AgeTimeout, core.store_age_timeout()),\n                };\n"
     "                let Tracked(o) = second.give_back(Tracked(h));\n"),
    ("the writer waits at its own shut gate before it opens it", "lock.rs", ADD,
     "        if let Some(d) = self.age.left() {\n            let tracked mut mine: Holding = vstd::pervasive::proof_from_false();\n"
     "            let _ = timeout_acquire(d, &self.lock, Tracked(&mut mine));\n        }\n" + ADD),
    ("the writer spins until the age limit before it opens the gate", "lock.rs", ADD,
     "        while let Some(_) = self.age.left() {}\n" + ADD),
    ("whatever the writer is told, it stores `GiveUp`", "lock.rs",
     "let v = reason.into();\n        let tracked s;", "let v = LockStatus::GiveUp.into();\n        let tracked s;",
     ("lock.rs", "store_status(reason, &mut g, w)", "store_status(LockStatus::GiveUp, &mut g, w)")),
    ("release stores `GiveUp` for another reason", "lock.rs", "permit.unlock(reason);", "permit.unlock(LockStatus::GiveUp);"),
    # ---- switches and beliefs that Verus accepts; the count above refuses them ----
    ("a writer may loop for ever", "lock.rs", "    pub fn unlock(&mut self, reason: LockStatus)\n",
     "    #[verifier::exec_allows_no_decreases_clause]\n    pub fn unlock(&mut self, reason: LockStatus)\n"),
    ("an assumption in the proven code", "lock.rs", "        let key = key.combined();\n",
     "        proof { assume(false); }\n        let key = key.combined();\n"),
    ("a proven function is no longer checked", "lock.rs", "    fn store_age_timeout",
     "    #[verifier::external_body]\n    fn store_age_timeout"),
    # ---- second review ----
    ("a reader says `GiveUp` whatever the writer stored", "lock.rs", DONE,
     "        (LockStatus::GiveUp, Ghost(outcome), Tracked(waited), heard)\n"),
    ("a reader says `AgeTimeout` although nobody stored it", "lock.rs", DONE,
     "        (LockStatus::AgeTimeout, Ghost(outcome), Tracked(waited), heard)\n"),
    ("an assumption under another name, and `unlock` adds no permits", "lock.rs", "add_permits(10,", "add_permits(0,",
     ("lock.rs", ADD.replace("(10,", "(0,"), "        proof { verus_builtin::assume_(false); }\n" + ADD.replace("(10,", "(0,"))),
    ("makes the proof of held permits `Copy`", "lock.rs", "} // verus!\n", "impl Clone for crate::outside::Holding {\n    fn clone(&self) -> Self { *self }\n}\nimpl Copy for crate::outside::Holding {}\n} // verus!\n"),
    ("an assumption with a comment inside, and `unlock` adds no permits", "lock.rs", "add_permits(10,", "add_permits(0,",
     ("lock.rs", ADD.replace("(10,", "(0,"), "        proof { assume // (\n (false); }\n" + ADD.replace("(10,", "(0,"))),
    ("the writer opens the gate only in a debug build", "lock.rs", "            self.unlock(LockStatus::Dangling);\n",
     "            debug_assert!({ self.unlock(LockStatus::Dangling); true });\n"),
    ("code outside `verus!` runs when a reader is dropped", "lock.rs", "} // verus!\n",
     "} // verus!\nimpl Drop for ReadLock {\n    fn drop(&mut self) {}\n}\n"),
]

def outside_verus(text):
    """What Verus does not see: everything but comments, `use` and `mod` outside the one `verus!` block."""
    code = re.sub(r'//[^\n]*|"(?:\\.|[^"\\])*"', "", text)
    start = code.find("verus! {")
    end, depth = start + len("verus! {"), 1
    while start >= 0 and depth and end < len(code):
        depth += {"{": 1, "}": -1}.get(code[end], 0)
        end += 1
    rest = code if start < 0 else code[:start] + code[end:]
    return re.sub(r"(?m)^\s*(use [^;]*;|mod \w+;|#!\[allow\([\w, ]*\)\])", "", rest).strip()


def check(mutant):
    name, file, old, new, *more = mutant
    with tempfile.TemporaryDirectory() as d:
        texts = {f.name: f.read_text() for f in HERE.glob("*.rs")}
        for file, old, new in [(file, old, new), *more]:
            if old:
                assert texts[file].count(old) == 1, (name, old, texts[file].count(old))
                texts[file] = texts[file].replace(old, new)
        for f, text in texts.items():
            (pathlib.Path(d) / f).write_text(text)
        found = [f for f, text in texts.items() if len(re.findall(UNCHECKED, text)) != TRUSTED.get(f, 0) or outside_verus(text)]
        if found:
            return f"{'rejected':12}{name}\n{'':14}script: something is trusted, unchecked or outside `verus!` in {', '.join(found)}"
        cmd = ["nice", VERUS, "--num-threads", "1", "--crate-type=lib", "lib.rs"]
        out = subprocess.run(cmd, capture_output=True, text=True, cwd=d, timeout=300)
    text = out.stdout + out.stderr
    res = re.search(r"results:: (\d+) verified, (\d+) errors", text)
    faked = "expression has mode spec, expected mode proof" in text  # a proof was made up
    faked = faked or "loop must have a `decreases` clause" in text  # Verus refuses a loop that may not end
    faked = faked or "Copy` cannot be implemented" in text  # a right cannot be copied
    verdict = "rejected" if faked else "NOT CHECKED" if not res else "accepted" if res[2] == "0" and out.returncode == 0 else "rejected"
    why = re.findall(r"^error: (?!aborting)(.*)\n +--> (\w+\.rs):", text, re.M)
    return f"{verdict:12}{name}" + "".join(f"\n{'':14}{f}: {e}" for e, f in dict.fromkeys(why))


with ThreadPoolExecutor(4) as pool:
    for line in pool.map(check, [m for m in MUTANTS if ONLY in m[0]]):
        print(line, flush=True)
