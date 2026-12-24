"""Compares the x86-64 machine code of `oneshot.rs` with that of futures-channel 0.3.34.

usage: python3 same_code.py FOLDER_OF_FUTURES_CHANNEL [VERUS [RUSTC]]
Both are compiled for the note type `()`, which Hyper uses. Compared are the calls and every
read and write of an atomic field, in the order of the machine code; not the plain instructions and
the places of fields, which differ because the copy keeps the 2 fields of a `Lock` apart.
"""
import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ORIG = pathlib.Path(sys.argv[1]) / "src"
VERUS = sys.argv[2] if len(sys.argv) > 2 else "verus"
RUSTC = sys.argv[3] if len(sys.argv) > 3 else "rustc"
USES = """
#[no_mangle] #[inline(never)] pub fn use_poll(r: &mut Receiver<()>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), Canceled>> { POLL }
#[no_mangle] #[inline(never)] pub fn use_send(s: Sender<()>) -> bool { SEND }
#[no_mangle] #[inline(never)] pub fn use_drop_sender(s: Sender<()>) { DROPS }
#[no_mangle] #[inline(never)] pub fn use_drop_receiver(r: Receiver<()>) { DROPR }
"""


def uses(poll, send, drops, dropr):
    return USES.replace("POLL", poll).replace("SEND", send).replace("DROPS", drops).replace("DROPR", dropr)


def body(asm, name):
    text = re.search(rf"^{name}:\n(.*?)^\.Lfunc_end", asm, re.S | re.M)[1]
    return [l.strip() for l in text.splitlines() if not re.match(r"\s*\.(cfi|p2align)|^\.L", l)]


def shape(lines, names):
    """Calls, atomic writes, and reads of the 4 atomic fields, in order; fields by name."""
    out = []
    for l in lines:
        at = re.search(r"(?<![-\w])(\d+)\(%\w+\)", l)
        field = names.get(at[1]) if at and re.match(r"(xchgb|movz?b\w?|cmpb|testb)\b", l) else None
        if field:
            out.append(("write " if l.startswith("xchg") else "read ") + field)
        elif l.startswith(("lock", "xchg", "mfence")):
            out.append(re.sub(r"%\w+", "REG", l))
        elif l.startswith("call") and "panicking" not in l:  # the `assert!` that is proven to hold
            out.append("call " + (re.findall(r"drop_slow", l) or ["through a pointer"])[0])
    return out


def fields(asm):
    """Where the 4 atomic fields are: dropping the sender writes them in this order."""
    at = dict.fromkeys(re.findall(r"xchgb\s+%\w+, (\d+)\(", "\n".join(body(asm, "use_drop_sender"))))
    names = dict(zip(at, ("complete", "rx_task lock", "tx_task lock")))
    rest = set(re.findall(r"xchgb\s+%\w+, (\d+)\(", "\n".join(body(asm, "use_poll")))) - set(names)
    assert len(names) == 3 and len(rest) == 1
    return names | {rest.pop(): "data lock"}


with tempfile.TemporaryDirectory() as t:
    d = pathlib.Path(t)
    (d / "orig").mkdir()
    lock = (ORIG / "lock.rs").read_text().split("#[cfg(test)]")[0]
    one = (ORIG / "oneshot.rs").read_text()
    one = one.replace("use futures_core::future::{FusedFuture, Future};", "use std::future::Future; pub trait FusedFuture { fn is_terminated(&self) -> bool; }")
    one = one.replace("futures_core::task", "std::task")
    one += uses("std::pin::Pin::new(r).poll(cx)", "s.send(()).is_ok()", "drop(s)", "drop(r)")
    (d / "orig/lock.rs").write_text(lock)
    (d / "orig/oneshot.rs").write_text(one)
    (d / "orig/lib.rs").write_text('extern crate alloc; extern crate core; mod lock; pub mod oneshot;')
    (d / "new").mkdir()
    for f in HERE.glob("*.rs"):
        (d / "new" / f.name).write_text(f.read_text())
    with (d / "new/oneshot.rs").open("a") as f:
        f.write(uses("r.poll(cx)", "s.send(()).0.is_ok()", "{ s.drop(); }", "{ r.drop(); }"))
    flags = ["-Copt-level=3", "-Ccodegen-units=1", "-Cpanic=abort"]
    for cmd, where in (
        ([RUSTC, "--edition=2021", "--crate-type=lib", *flags, f"--emit=asm={d}/orig.s", "lib.rs"], d / "orig"),
        ([VERUS, "--no-verify", "--compile", "--crate-type=lib", *flags, f"--emit=asm={d}/new.s", "lib.rs"], d / "new"),
    ):
        r = subprocess.run(cmd, cwd=where, capture_output=True, text=True)
        if r.returncode:
            sys.exit(r.stderr[-4000:])
    a, b = (d / "orig.s").read_text(), (d / "new.s").read_text()

for f in ("poll", "send", "drop_sender", "drop_receiver"):
    x, y = body(a, f"use_{f}"), body(b, f"use_{f}")
    sx, sy = shape(x, fields(a)), shape(y, fields(b))
    print(f"{f:14}{'same' if sx == sy else 'DIFFERENT'} ({len(sx)} operations)")
    if sx != sy or "-v" in sys.argv:
        print("   original:", sx, "\n   copy:    ", sy)
