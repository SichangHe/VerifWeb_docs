/* Fuzzy search with the ranking of the original (Sellers distance with transpositions, threshold 0.6). */
const symbols = /^[`~!@#$%^&*()\-=_+{}[\]\|\\;':",./<>?]+$/;
let segmenter;
export function normalize(text) {
  const out = []; let space = true;
  for (const { segment: c } of (segmenter ??= new Intl.Segmenter()).segment(text.toLocaleLowerCase())) {
    if (/^\s+$/.test(c)) { if (!space) out.push(" "); space = true; continue; }
    if (symbols.test(c)) continue;
    out.push(c.normalize());
    space = false;
  }
  while (out.at(-1) === " ") out.pop();
  return out;
}
/** keys[i] = normalized search keys of item i. Returns item indices, best first. */
export function search(keys, query) {
  const q = normalize(query), m = q.length, found = [];
  if (!m) return keys.flatMap((ks, i) => ks.some((k) => !k.length) ? [i] : []);
  let cols = [];
  for (let index = 0; index < keys.length; index++) {
    let best;
    for (let keyIndex = 0; keyIndex < keys[index].length; keyIndex++) {
      const t = keys[index][keyIndex];
      let g = m, h = 0;
      while (cols.length <= t.length) cols.push(new Int32Array(m + 1));
      for (let i = 0; i <= m; i++) cols[0][i] = i;
      for (let j = 1; j <= t.length; j++) {
        const p = cols[j - 1], s = cols[j], c = t[j - 1];
        s[0] = 0;
        for (let i = 0; i < m; i++) {
          const cost = q[i] === c ? 0 : 1;
          let v = Math.min(s[i] + 1, p[i + 1] + 1, p[i] + cost);
          if (i && j > 1 && q[i] === t[j - 2] && q[i - 1] === c) v = Math.min(v, cols[j - 2][i - 1] + cost);
          s[i + 1] = v;
        }
        if (s[m] < g) { g = s[m]; h = j; }
      }
      const score = 1 - g / m;
      if (!t.length || score < 0.6) continue;
      let n = h;
      for (let i = m - 1; i > 0 && n > 1; i--) n = cols[n][i] < cols[n - 1][i] ? n : n - 1;
      const item = { index, keyIndex, score, start: n - 1, diff: Math.abs(t.length - m) };
      if (!best || compare(item, best) < 0) best = item;
    }
    if (best) found.push(best);
  }
  return found.sort(compare).map((x) => x.index);
}
const compare = (a, b) => b.score - a.score || a.start - b.start || a.keyIndex - b.keyIndex || a.diff - b.diff || a.index - b.index;
/** The strings an icon can be found by. */
export const searchKeys = ([title, slug, , , , aliases, license]) =>
  [title, slug, aliases?.aka, aliases?.old, aliases?.dup?.map((d) => d.title), Object.values(aliases?.loc ?? {}), license || undefined].flat(2).filter(Boolean);
