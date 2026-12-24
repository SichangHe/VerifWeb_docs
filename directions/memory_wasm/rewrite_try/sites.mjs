/** Per-site settings. `blocked`: trackers, ads and bot checks, blocked in both versions so they cannot explain a memory gap.
 * `key`: identity of an API request, ignoring parts that do not affect the answer; times relative to now are rounded. `api`: requests whose answers are app data.
 * `onePage`: only addresses with these paths are in scope, see `pageSetup`. `t0`: what the clock shows at the start. `varies`: text that changes by itself, not compared.
 * `privateKeys`: localStorage keys that hold random ids or times, not compared. */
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
  guardian: {
    url: "https://www.theguardian.com/international", onePage: "^/international$", t0: 1798058400000,
    blocked: /ophan\.theguardian|sourcepoint|privacy-mgmt|googletag|doubleclick|google-analytics|\.commercial\.js|sentry|braze|scorecardresearch|permutive|imrworldwide/,
    api: /api\.nextgen|contributions\.guardianapis|guardianapis\.com|\.json/,
    key: (r) => `${r.method()} ${r.url()}`,
    words: ["climate", "football", "a", "ukraine war", "zzqqxx"],
    varies: "(?<=REFPVID=|[pP]age[vV]iewId(%22|\")(%3A|:)(%22|\"))\\w+",
  },
  xe: {
    url: "https://www.xe.com/currencyconverter/", onePage: "^/currencyconverter/", t0: 1798058400000,
    blocked: /googletagmanager|google-analytics|amplitude|hs-scripts|hs-analytics|hs-banner|hubspot|cloudflare\.com\/cdn-cgi|cdn-cgi|doubleclick|facebook|bing|sentry/,
    api: /xe\.com\/api\//,
    key: (r) => `${r.method()} ${r.url()} ${r.postData() ?? ""}`.trim(),
    words: ["100", "1.5", "250000", "gbp", "yen", "a", "0", "-3", "zzqqxx", "1,234.56"],
    varies: "(?<=refresh in )\\d+|(?<=^[+-]?)\\d+(\\.\\d+)?(?=%$)", privateKeys: "^AMP_|^userId$",
    // the turning globe, the reviews that change every 6 seconds and the countdown to the next refresh; which changes in percent show depends on that refresh too
    clockDriven: 'svg.tgl, #reviews figure, button[aria-label^="Rates will refresh"], :has(> button[aria-label^="Rates will refresh"])',
  },
  github: {
    url: "https://github.com/react/react", onePage: "^/react/react$", t0: 1798058400000,
    blocked: /collector\.github|api\.github\.com\/_private\/browser|\/_private\/browser/,
    api: /^https:\/\/github\.com\/(?!react\/react$)/,
    key: (r) => `${r.method()} ${r.url()}`,
    words: ["fiber", "readme", "a", "main", "v19", "compiler", "zzqqxx"],
    privateKeys: "^offline_cache_",
    hoverMs: 800, // as people do; without it the original often misses the press, since it fetches a dialog's code only once the pointer is there
  },
};
