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
    ("unchanged", "hyper.rs", "", ""),
    ("Hyper before its fix: the answer task ends without telling the upload task", "hyper.rs",
     "                self.when.cancel();\n", ""),
    ("the answer task tells although the caller has not given up", "hyper.rs",
     "                    Poll::Pending => {\n                        self.call_back = Some(call_back);\n                        return Poll::Pending;\n                    }",
     "                    Poll::Pending => (),"),
    ("the answer task tells although the answer came", "hyper.rs",
     "                call_back.send(Ok(res));\n", "                call_back.send(Ok(res));\n                self.when.cancel();\n"),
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
