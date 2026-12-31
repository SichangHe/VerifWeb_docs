"""Medians and ceiling from ceiling.mjs output, MB. python3 -I summarize.py RUN_DIR   (authored by agents)"""
import glob, json, os, statistics as st, sys
runs = {}
for f in glob.glob(sys.argv[1] + "/*.jsonl"):
    for line in open(f):
        r = json.loads(line)
        if "failed" in r or r["swap"] or any("panicked" in e or "unreachable" in e for e in r["errors"]):
            print("not counted:", r["name"], r["i"], r.get("failed") or r["errors"] or "swap")
        else:
            runs.setdefault(r["name"], []).append(r)
peaks = {n: st.median(r["peak"] for r in rs) for n, rs in runs.items()}
MB = 2**20 / 1e6
wasm = {n: st.median(r["wasm"] for r in rs) for n, rs in runs.items()}
ceilings, heaps = [], []
for n, rs in sorted(runs.items()):
    p = [r["peak"] * MB for r in rs]
    c = (peaks[n] - peaks["blank"]) / (peaks[n] - peaks["empty"]) if n not in ("empty", "blank") else None
    h = (wasm[n] - wasm["blank"]) / (peaks[n] - peaks["empty"]) if c is not None else None
    if c is not None: ceilings.append(c); heaps.append(h)
    med = lambda k: st.median(r["stages"].get(k, 0) for r in rs) * MB
    print(f"{n:26} runs {len(rs)} peak {st.median(p):4.0f} ({min(p):.0f}-{max(p):.0f}) load {med('load'):4.0f} use {med('use'):4.0f} wasm {st.median(r['wasm'] for r in rs)*MB:4.0f}", "" if c is None else f"ceiling {c:.0%} rust heap growth {h:.0%}")
print(f"median ceiling {st.median(ceilings):.1%} of {len(ceilings)}")
print(f"median rust heap growth {st.median(heaps):.1%}: most that stored document data can be")
