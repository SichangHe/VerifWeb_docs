import fs from "fs";
const { instance } = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]));
const x = instance.exports, file = fs.readFileSync(process.argv[3]);
const p = x.input(file.length);
new Uint8Array(x.memory.buffer, p, file.length).set(file);
const t = performance.now();
const out = x.run(p, file.length);
const [live, peak] = new Uint32Array(x.memory.buffer, out, 2);
console.log(JSON.stringify({ live_MB: +(live / 1e6).toFixed(1), peak_MB: +(peak / 1e6).toFixed(1), wasm_MB: +(x.memory.buffer.byteLength / 1e6).toFixed(1), load_s: +((performance.now() - t) / 1000).toFixed(1) }));
