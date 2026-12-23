/** Per-site settings. `blocked`: trackers, ads and bot checks, blocked in both versions so they cannot explain a memory gap.
 * `key`: identity of an API request, ignoring parts that do not affect the answer; times relative to now are rounded. `api`: requests whose answers are app data. */
const sortKeys = (v) => Array.isArray(v) ? v.map(sortKeys) : v && typeof v === "object" ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, sortKeys(v[k])])) : v;
export const sites = {
  hn: {
    url: "https://hn.algolia.com/",
    blocked: /google-analytics|googletagmanager|telemetry\.algolia|insights\.algolia|search-insights|isalive/,
    api: /algolia\.net|algolianet\.com|\/api\/v1\//,
    key: (r) => { const u = new URL(r.url()); return /algolia(net)?\.(net|com)$/.test(u.host) && r.postData() ? `POST ${u.pathname} ${JSON.stringify(sortKeys(JSON.parse(r.postData()))).replace(/(created_at_i[<>=]+)(\d+)(\.\d+)?/g, (_, a, t) => a + Math.round(t / 1e4) + "e4")}` : `${r.method()} ${r.url()}`; },
    words: ["rust", "memory", "webassembly", "ask hn", "zzqqxx", "react vs", "\"open source\"", "a", "2020 linux"],
  },
  icons: {
    url: "https://simpleicons.org/",
    blocked: /cdn-cgi\/(?!scripts\/.*rocket-loader)|cloudflareinsights|carbonads/,
    api: /api\.|\.wasm$|\.json$/,
    key: (r) => `${r.method()} ${r.url()}`,
    words: ["git", "google", "#ff0000", "zzqqxx", "a", "react", "micro", "adobe ph", "é"],
  },
};
