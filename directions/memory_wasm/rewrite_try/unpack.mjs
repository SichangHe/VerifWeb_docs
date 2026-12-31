/** node unpack.mjs SITE -> writes the recorded responses under data/SITE/served/HOST/PATH, for people and agents to read. */
import fs from "fs"; import path from "path";
const dir = path.join(import.meta.dirname, "data", process.argv[2]);
for (const f of fs.readdirSync(path.join(dir, "net")).filter((f) => f.endsWith(".json"))) {
  const { key } = JSON.parse(fs.readFileSync(path.join(dir, "net", f))); const [method, url] = key.split(" ");
  if (method !== "GET") continue;
  const u = new URL(url), out = path.join(dir, "served", u.host, (/\.\w+$/.test(u.pathname) ? u.pathname : path.join(u.pathname, "index")) + u.search.replaceAll("/", "_").slice(0, 100));
  fs.mkdirSync(path.dirname(out), { recursive: true }); fs.copyFileSync(path.join(dir, "net", f.replace(/\.json$/, "")), out);
}
