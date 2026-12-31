/** Serves a built app directory (index.html + pkg/) on a free local port. */
import fs from "fs";
import http from "http";
import path from "path";
export const serve = (dir) => new Promise((done) => {
  const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" };
  const server = http.createServer((req, res) => {
    const file = path.join(path.resolve(dir), path.normalize(req.url === "/" ? "/index.html" : req.url.split("?")[0]));
    if (!fs.existsSync(file)) return res.writeHead(404).end();
    res.writeHead(200, { "content-type": types[path.extname(file)] ?? "application/octet-stream" }).end(fs.readFileSync(file));
  });
  server.listen(0, "127.0.0.1", () => done({ url: `http://127.0.0.1:${server.address().port}/`, close: () => server.close() }));
});
