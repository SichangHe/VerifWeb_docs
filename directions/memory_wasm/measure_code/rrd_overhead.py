#!/usr/bin/env python3
# (authored by agents) Where a recording's bytes go by column, and what tighter forms of the overhead would cost.
# Reads the .rrd framing itself; needs pyarrow and lz4.  Usage: python3 -I rrd_overhead.py FILE.rrd
# Chunks are as written in the file: the viewer also merges small ones on load, which this does not model.
import collections, struct, sys
import lz4.block, pyarrow as pa

def fields(b):
    """Top-level protobuf fields: {number: int or bytes}."""
    i, out = 0, {}
    def varint():
        nonlocal i
        v = s = 0
        while True:
            x = b[i]; i += 1; v |= (x & 127) << s; s += 7
            if x < 128: return v
    while i < len(b):
        key = varint()
        if key & 7 == 0: out[key >> 3] = varint()
        elif key & 7 == 2: n = varint(); out[key >> 3] = b[i:i + n]; i += n
        else: raise ValueError("wire type")
    return out

def delta_bytes(v):
    """Per block of 128: first value, smallest delta, width (17 B), then bit-packed delta - smallest."""
    total = 0
    for s in range(0, len(v), 128):
        d = [b - a for a, b in zip(v[s:s + 128], v[s + 1:s + 128])]
        width = (max(d) - min(d)).bit_length() if d else 0
        total += 17 + (len(d) * width + 7) // 8
    return total

def walk(a, name, t):
    ty, n = a.type, len(a)
    if a.null_count: t[name, "validity"] += (n + 7) // 8
    if pa.types.is_list(ty) or pa.types.is_binary(ty) or pa.types.is_string(ty):
        o = memoryview(a.buffers()[1]).cast("i")[a.offset:a.offset + n + 1].tolist()
        t[name, "offsets"] += 4 * len(o)
        if len({y - x for x, y in zip(o, o[1:])}) <= 1: t["all", "offsets_of_constant_stride"] += 4 * len(o)
        if pa.types.is_list(ty): walk(a.values.slice(o[0], o[-1] - o[0]), name, t)
        else:
            t[name, "payload"] += o[-1] - o[0]
            data = a.buffers()[2]
            for x, y in zip(o, o[1:]):
                head = bytes(data[x:min(y, x + 8)])
                kind = "png" if head.startswith(b"\x89PNG") else "jpeg" if head.startswith(b"\xff\xd8") else None
                if kind: t["all", kind + "_bytes"] += y - x
    elif pa.types.is_fixed_size_list(ty): walk(a.flatten(), name, t)
    elif pa.types.is_struct(ty):
        for i in range(ty.num_fields): walk(a.field(i), name, t)
    elif pa.types.is_boolean(ty): t[name, "payload"] += (n + 7) // 8
    elif pa.types.is_union(ty): t[name, "union"] += a.nbytes
    elif ty == pa.null(): pass
    else:
        leaf = ty.byte_width
        # A blob is logged as List<uint8>: look at the first bytes of the whole run for an image header.
        t[name, "payload"] += leaf * n

def main(path):
    f = memoryview(open(path, "rb").read())
    i, stores = 12, collections.defaultdict(lambda: collections.Counter())
    while i + 16 <= len(f):
        kind, n = struct.unpack_from("<QQ", f, i); i += 16
        if kind == 0: break
        body = bytes(f[i:i + n]); i += n
        if kind != 2: continue
        m = fields(body)
        store = fields(m[1]).get(1)
        payload = m[5]
        if m.get(3) and m[3] != len(payload): payload = lz4.block.decompress(payload, uncompressed_size=m[3])
        t = stores[store]
        for batch in pa.ipc.open_stream(payload):
            entity = batch.schema.metadata.get(b"rerun:entity_path", b"?").decode()
            t["all", "chunks"] += 1; t["all", "rows"] += batch.num_rows
            t["all", "ipc_bytes"] += len(payload)
            t["all", "schema_metadata_text"] += sum(len(k) + len(v) for md in [batch.schema.metadata, *(x.metadata or {} for x in batch.schema)] for k, v in md.items())
            for field, col in zip(batch.schema, batch.columns):
                role = (field.metadata or {}).get(b"rerun:kind", b"data").decode()
                if role in ("control", "row_id"):
                    raw = col.storage if isinstance(col, pa.ExtensionArray) else col
                    b = bytes(raw.buffers()[1])[raw.offset * 16:(raw.offset + len(raw)) * 16]
                    ids = [(b[k:k + 8], int.from_bytes(b[k + 8:k + 16], "big")) for k in range(0, len(b), 16)]
                    runs = bool(ids) + sum(not (p[0] == q[0] and p[1] + 1 == q[1]) for p, q in zip(ids, ids[1:]))
                    t["row_id", "payload"] += len(b); t["row_id", "as_base_count"] += 20 * runs
                elif role in ("index", "time"):
                    v = col.cast(pa.int64()).to_pylist()
                    t["time", "payload"] += 8 * len(v); t["time", "as_block_delta"] += delta_bytes(v)
                else:
                    name = f"{entity} {field.name}"
                    walk(col.storage if isinstance(col, pa.ExtensionArray) else col, name, t)
                    if col.type.num_fields and pa.types.is_list(col.type):
                        v = col.flatten()
                        if pa.types.is_list(v.type) and v.type.value_type == pa.uint8():
                            for x in v:
                                head = bytes(x.values.slice(0, 8).to_pylist()) if len(x) else b""
                                kind_ = "png" if head.startswith(b"\x89PNG") else "jpeg" if head.startswith(b"\xff\xd8") else "other_u8"
                                t["all", kind_ + "_blob_bytes"] += len(x)
    for store, t in stores.items():
        print(f"== store kind {store}")
        for (name, what), v in sorted(t.items()): print(f"  {name} | {what}: {v}")

main(sys.argv[1])
