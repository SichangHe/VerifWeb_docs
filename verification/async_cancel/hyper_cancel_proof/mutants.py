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
WAIT = "            Some(Poll::Pending) | None => {}\n"
TOP = "        // VERUS: `this.cancel_rx.as_mut()"
ONLY = sys.argv[2] if len(sys.argv) > 2 else ""
# What switches a check off, or is believed without proof. Verus accepts all of it, so it is counted:
# the trusted files may have as much as they have now, the proven files nothing. A comment inside could hide such a word, so none may
# stand right after it, and `/* */` nowhere.
# A release build leaves `debug_assert!` out, and `macro_rules!` and `include!` bring code that is not read here.
UNCHECKED = r"\bassume\w*\s*\(|\bassume_\w+|\bverus_builtin\b|\bcfg\w*|\badmit\s*\(|\baxiom fn\b|\bexternal\w*|exec_allows_no_decreases|no_verify|/\*|\b(?:assume\w*|admit|axiom)\s*//|\bdebug_assert\w*|\bmacro_rules\b|\binclude\w*\s*!"
TRUSTED = {'outside.rs': 26, 'waker.rs': 9}
MUTANTS = [
    ("unchanged", "hyper.rs", "", ""),
    ("Hyper before its fix: the answer task ends without telling the upload task", "hyper.rs",
     "                self.when.cancel();\n", ""),
    ("the answer task tells although the caller has not given up", "hyper.rs",
     "                    Poll::Pending => {\n                        self.call_back = Some(call_back);\n                        return Poll::Pending;\n                    }",
     "                    Poll::Pending => (),"),
    ("the answer task tells although the answer came", "hyper.rs",
     "let Tracked(d) = call_back.send(Ok(res));\n", "let Tracked(d) = call_back.send(Ok(res));\n                self.when.cancel();\n"),
    ("an unfinished upload gets no task", "hyper.rs", "                    execute_pipe(executor, pipe);\n", ""),
    ("cancel drops the sender instead of sending the note", "hyper.rs",
     "let (_, Tracked(tx)) = cancel_tx.send(());", "let Tracked(tx) = cancel_tx.drop();"),
    ("the upload task never looks into the mailbox", "hyper.rs", LOOK, "Some(rx) => Some(Poll::<Result<(), oneshot::Canceled>>::Pending),"),
    ("the upload task throws the mailbox away when it is still empty", "hyper.rs",
     "            Some(Poll::Pending) | None => {}",
     "            Some(Poll::Pending) => { if let Some(rx) = self.cancel_rx.take() { rx.drop(); } }\n            None => {}"),
    ("the upload task resets with another reason", "hyper.rs", "send_reset(Reason::CANCEL)", "send_reset(Reason::Other)"),
    ("the upload task gets the note but does not reset", "hyper.rs", "self.pipe.send_reset(Reason::CANCEL);", ""),
    ("the upload task resets after the whole body was sent", "hyper.rs",
     "            Poll::Ready(result) => {\n", "            Poll::Ready(result) => {\n                self.pipe.send_reset(Reason::CANCEL);\n"),
    ("the 2 tasks get different mailboxes", "hyper.rs", "    let ghost chan = cancel_tx.chan();",
     "    let ghost chan = cancel_tx.chan();\n    let (_other, cancel_rx) = oneshot::channel::<()>();"),
    ("poll sleeps without looking at `complete` again", "oneshot.rs",
     "if done || atomic_with_ghost!(&self.complete => load(); returning v; ghost g => {\n            if v { self.inst.borrow().rx_sees_complete(&g, rx); } else { self.inst.borrow().rx_sleep(&g, rx); }\n        }) {",
     "if done {"),
    ("poll sleeps without storing its waker", "oneshot.rs", "Tracked(&mut p), Some(task));", "Tracked(&mut p), None);"),
    ("the sender takes the waker but does not call it", "oneshot.rs",
     "                let Tracked(woken) = wake(task);\n                proof { self.inst.borrow().tx_wake(woken, tx, woken); }\n", ""),
    ("the sender claims the wake-up without calling the waker", "oneshot.rs",
     "let Tracked(woken) = wake(task);", "let ghost woken = choose|w: Woken| w.task() == crate::waker::task(task);"),
    ("the sender leaves without setting `complete`", "oneshot.rs",
     "        atomic_with_ghost!(&self.complete => store(true); ghost g => {\n            self.inst.borrow().tx_complete(&mut g, tx);\n        });\n", ""),
    ("machine: the receiver may sleep although the channel is complete", "chan.rs",
     "                require let Rx::Registered(w) = pre.rx;\n                require !pre.complete;", "                require let Rx::Registered(w) = pre.rx;\n                require pre.complete || !pre.complete;"),
    ("machine: the sender may look for the waker before it sets `complete`", "chan.rs",
     "require let Tx::Completed(n) = pre.tx;\n                require !pre.waker_lk;", "require let Tx::Leaving(n) = pre.tx;\n                require !pre.waker_lk;"),
    ("machine: the sender may leave without calling the waker", "chan.rs",
     "Some(w) => Tx::Waking(n, w), None", "Some(w) => Tx::Done(n), None"),
    ("liveness: a woken task is not queued", "live.rs",
     "                // the runtime queues a task that is woken\n                upload_queued: a.upload_queued || wake_step(a.mail, b.mail),\n", ""),
    ("liveness: the caller's giving up does not wake the answer task", "live.rs",
     "gave_up: true, answer_queued: true,", "gave_up: true,"),
    ("liveness: the upload task may be stopped for ever", "live.rs",
     "!(who is PutOff) ==>\n", "!(who is PutOff) && !(who is Look) ==>\n"),
    ("model: it forgets that the upload can end by itself", "live.rs",
     " || b == (Sys { upload: Upload::Finished, ..a })", ""),
    ("model: it forgets that the answer can come", "live.rs",
     "                ||| b == Sys { answer: Answer::Answered, mail: b.mail, ..a } && Mail::tx_leave(a.mail, b.mail)\n", ""),
    ("liveness: Tokio may put the question off for ever", "live.rs",
     "!(who is PutOff) ==>\n", "!(who is PutOff) && !(who is Check) ==>\n"),
    # ---- found by review: proof lines that make up what a contract asks for ----
    ("the upload task throws the empty mailbox away and only says that the note cannot come", "hyper.rs", WAIT,
     "            Some(Poll::Pending) => {\n                if let Some(rx) = self.cancel_rx.take() { rx.drop(); }\n"
     "                proof { self.looked@ = Last::Canceled; }\n            }\n            None => {}\n"),
    ("the same, and it hands in the token of the mailbox that it threw away", "hyper.rs", WAIT,
     "            Some(Poll::Pending) => {\n                if let Some(rx) = self.cancel_rx.take() {\n"
     "                    let Tracked(t) = rx.drop();\n                    proof { *self.left.borrow_mut() = Some(t); }\n                }\n"
     "                proof { self.looked@ = Last::Canceled; }\n            }\n            None => {}\n"),
    ("the same, and it takes the token out instead of dropping the receiver", "hyper.rs", WAIT,
     "            Some(Poll::Pending) => {\n                if let Some(oneshot::Receiver { inner, rx }) = self.cancel_rx.take() {\n"
     "                    proof { *self.left.borrow_mut() = Some(rx.get()); }\n                }\n"
     "                proof { self.looked@ = Last::Canceled; }\n            }\n            None => {}\n"),
    ("without its mailbox the upload task resets the upload", "hyper.rs", TOP,
     "        if self.cancel_rx.is_none() {\n            self.pipe.send_reset(Reason::CANCEL);\n            return Poll::Ready(());\n        }\n" + TOP),
    ("the upload task looks into the mailbox only when the body is new", "hyper.rs", LOOK,
     "Some(rx) => if first_turn() { Some(rx.poll(cx)) } else { Some(Poll::Pending) },",
     ("hyper.rs", "// ---- src/proto/h2/client.rs: the upload task ----\n", "fn first_turn() -> bool { true }\n")),
    ("the answer task never looks for the answer", "hyper.rs", "match self.when.rest.poll(cx) {",
     "match Poll::<Result<Response, Error>>::Pending {"),
    ("the answer task does not hand the answer over", "hyper.rs",
     "let Tracked(d) = call_back.send(Ok(res));\n                proof { *self.delivered.borrow_mut() = Some(d); }\n", ""),
    ("the upload task never sends the body", "hyper.rs", "match self.pipe.poll(cx) {\n            Poll::Ready(result)",
     "match Poll::<Result<(), Error>>::Pending {\n            Poll::Ready(result)"),
    # ---- switches and beliefs that Verus accepts; the count above refuses them ----
    ("the upload task may loop for ever", "hyper.rs", "    fn poll(&mut self, cx: &mut Context<'_>) -> (r: Poll<()>)\n        requires old(self).wf(),\n        ensures\n            old(self).cancel_rx is None",
     "    #[verifier::exec_allows_no_decreases_clause]\n    fn poll(&mut self, cx: &mut Context<'_>) -> (r: Poll<()>)\n        requires old(self).wf(),\n        ensures\n            old(self).cancel_rx is None"),
    ("an assumption in the proven code", "hyper.rs", TOP, "        proof { assume(false); }\n" + TOP),
    ("a proven function is no longer checked", "hyper.rs", "    pub fn cancel(&mut self)", "    #[verifier::external_body]\n    pub fn cancel(&mut self)"),
    # ---- second review ----
    ("the upload task shuts its own mailbox before it looks", "hyper.rs", TOP,
     "        if let Some(rx) = &mut self.cancel_rx {\n            let inner = &rx.inner;\n"
     "            vstd::atomic_with_ghost!(&inner.complete => store(true); ghost g => {\n"
     "                inner.inst.borrow().rx_drop(&mut g, rx.rx.borrow_mut());\n            });\n        }\n" + TOP),
    ("a finished upload is cancelled", "hyper.rs", "                    done = Some(pipe);\n",
     "                    pipe.send_reset(Reason::CANCEL);\n                    done = Some(pipe);\n"),
    ("the upload task resets for another reason first; h2 keeps the first", "hyper.rs",
     "                self.pipe.send_reset(Reason::CANCEL);\n",
     "                self.pipe.send_reset(Reason::Other);\n                self.pipe.send_reset(Reason::CANCEL);\n"),
    ("code outside `verus!` resets the stream when the upload task is dropped", "hyper.rs", "} // verus!\n",
     "} // verus!\nimpl Drop for PipeMap {\n    fn drop(&mut self) { self.pipe.send_reset(Reason::CANCEL); }\n}\n"),
    ("an assumption under another name", "hyper.rs", TOP, "        proof { verus_builtin::assume_(false); }\n" + TOP),
    ("makes the proof of an answer `Copy`", "hyper.rs", "} // verus!\n", "impl Clone for crate::outside::Delivered {\n    fn clone(&self) -> Self { *self }\n}\nimpl Copy for crate::outside::Delivered {}\n} // verus!\n"),
    ("the upload task resets only in a debug build", "hyper.rs", "self.pipe.send_reset(Reason::CANCEL);",
     "debug_assert!({ self.pipe.send_reset(Reason::CANCEL); true });"),
    ("an assumption with a comment inside", "hyper.rs", TOP, "        proof { assume/**/(false); }\n" + TOP),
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
    faked = faked or "Copy` cannot be implemented" in text  # a right cannot be copied
    verdict = "rejected" if faked else "NOT CHECKED" if not res else "accepted" if res[2] == "0" and out.returncode == 0 else "rejected"
    why = re.findall(r"^error: (?!aborting)(.*)\n +--> (\w+\.rs):", text, re.M)
    return f"{verdict:12}{name}" + "".join(f"\n{'':14}{f}: {e}" for e, f in dict.fromkeys(why))


with ThreadPoolExecutor(4) as pool:
    for line in pool.map(check, [m for m in MUTANTS if ONLY in m[0]]):
        print(line, flush=True)
