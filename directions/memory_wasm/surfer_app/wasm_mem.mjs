// wasm32 version of `harness mem` (same pointer and layout sizes as Surfer in the browser).
// node wasm_mem.mjs TARGET/wasm32-unknown-unknown/release/harness.wasm FILE.ftr
import fs from "fs";
const NAMES = ["transactions", "attributes", "relations_in_file", "relation_copies_in_tx", "live", "peak_over_start", "live_blocks",
  "attr_names", "attr_string_values", "attr_vec_slots", "relation_copies", "relation_list", "times_biguint", "tx_vec_slots",
  "dictionary", "rest"];
const { instance } = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]));
const x = instance.exports, file = fs.readFileSync(process.argv[3]);
const p = x.input(file.length);
new Uint8Array(x.memory.buffer, p, file.length).set(file);
const t = performance.now();
const out = x.run(p, file.length);
const s = (performance.now() - t) / 1000;
const m = new BigUint64Array(x.memory.buffer, out, NAMES.length);
console.log(JSON.stringify({ file_bytes: file.length, load_and_free_s: +s.toFixed(2), wasm_bytes: x.memory.buffer.byteLength,
  ...Object.fromEntries(NAMES.map((k, i) => [k, Number(m[i])])) }));
