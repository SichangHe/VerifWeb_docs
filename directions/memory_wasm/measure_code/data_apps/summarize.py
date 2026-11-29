"""Prints one line per run of results.jsonl: renderer memory breakdown and app-data estimate, in MiB."""
import json
import sys

M = 1 << 20
for line in open(sys.argv[1]):
    d = json.loads(line)
    procs = d["procs"]
    rend = [p for k, p in procs.items() if k.startswith("renderer")]
    gpu = sum(p["pss"] or 0 for k, p in procs.items() if k.startswith("GPU"))
    r = rend[0]
    t = r["top"]
    dom = t.get("blink_gc", 0) + t.get("partition_alloc", 0)
    data = d.get("app_data_js_bytes")
    name = d["app"] + (f"/{d['rrd']}" if d.get("rrd") else "")
    print(
        f"{name:28} n={d['n']:>6} rend={r['pss']/M:6.0f} gpu={gpu/M:5.0f} v8={t.get('v8',0)/M:5.1f} "
        f"wasm={d['wasm_mem']/M:6.1f} blinkgc={t.get('blink_gc',0)/M:5.1f} pa={t.get('partition_alloc',0)/M:5.1f} "
        f"malloc={t.get('malloc',0)/M:5.1f} cc={t.get('cc',0)/M:5.1f} disc={t.get('discardable',0)/M:5.1f} "
        f"canvas+webgl={(t.get('canvas',0)+t.get('webgl',0))/M:5.1f} nodes={d['Nodes']:.0f} "
        f"data_js={(data or 0)/M:5.1f} ser={(d.get('serialized_bytes') or 0)/M:5.2f} ms={d['loadMs']}"
    )
