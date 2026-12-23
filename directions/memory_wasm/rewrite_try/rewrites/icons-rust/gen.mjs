// Converts data found in the served files into the files the Rust app uses.
import fs from 'fs'; import path from 'path';
const here = import.meta.dirname, A = path.join(here, '../../data/icons/served/simpleicons.org/assets'), out = path.join(here, 'app/data');
const read = (p) => fs.readFileSync(path.join(A, p), 'utf8');
const find = (re) => fs.readdirSync(A).find((f) => re.test(f));
// catalog
const wasm = find(/^icon-catalog.*\.wasm$/);
const { instance: { exports: x } } = await WebAssembly.instantiate(fs.readFileSync(path.join(A, wasm)));
fs.writeFileSync(path.join(here, 'catalog.json'), new Uint8Array(x.memory.buffer, x.catalogOffset(), x.catalogLength()));
// translations: the object literals between the first language and the language-code enum
const hooks = read(find(/^hooks-/));
const map = /,(\w+)=\{en:(\w+),zh:\w+,"zh-Hant"|,(\w+)=\{en:(\w+),zh:/.exec(hooks);
const mapStart = map.index + 1, mapEnd = hooks.indexOf('}', mapStart) + 1;
const mapSrc = hooks.slice(hooks.indexOf('{', mapStart), mapEnd);
const names = [...mapSrc.matchAll(/(?:"([\w-]+)"|(\w+)):([\w$]+)/g)].map((m) => [m[1] ?? m[2], m[3]]);
const first = Math.min(...names.map(([, v]) => hooks.search(new RegExp(`[ ,;]${v.replace('$', '\\$')}=\\{advertisement:`))));
const enumAt = hooks.lastIndexOf('function(e){return e.Arabic', mapStart);
const body = hooks.slice(first, hooks.lastIndexOf(',', enumAt)).replace(/^[ ,;]/, '');
const i18n = new Function(`var ${body}; return {${names.map(([k, v]) => `"${k}":${v}`).join(',')}};`)();
// the header's few labels live in a second table of the UI chunk
const ui = read(find(/^ui-/));
const table = /var (\w+)=(\{\[\w+\.Arabic\]:\{global:)/.exec(ui);
let end = table.index + table[0].length - table[2].length, level = 0;
const begin = end;
for (; end < ui.length; end++) { const c = ui[end]; if (c === '`') { end = ui.indexOf('`', end + 1); continue; } if (c === '{') level++; if (c === '}' && --level === 0) break; }
const codes = { Arabic: 'ar', Chinese: 'zh', ChineseTraditional: 'zh-Hant', Dutch: 'nl-NL', English: 'en', Finnish: 'fi-FI', French: 'fr-FR', German: 'de-DE', GermanSwiss: 'de-CH', Greek: 'el-GR', Hindi: 'hi-IN', Italian: 'it-IT', Japanese: 'ja-JP', Korean: 'ko-KR', NorwegianBokmal: 'nb-NO', Polish: 'pl-PL', Portuguese: 'pt-PT', Romanian: 'ro-RO', Russian: 'ru-RU', SerbianCyrillic: 'sr-Cyrl-RS', SerbianLatin: 'sr-Latn-RS', Spanish: 'es-ES', Swedish: 'sv-SE', Turkish: 'tr-TR', Ukrainian: 'uk-UA' };
const enumName = /\[(\w+)\.Arabic\]/.exec(table[2])[1];
const labels = new Function(enumName, `return ${ui.slice(begin, end + 1)}`)(codes);
for (const code in i18n) i18n[code].global = (labels[code] ?? labels.en).global;
fs.writeFileSync(path.join(out, 'i18n.json'), JSON.stringify(i18n));
// extensions and libraries listed in the header menu
const controls = read(find(/^controls-.{8}\.js$/));
const a = controls.indexOf('var Z=`<svg role="img"') >= 0 ? controls.indexOf('var Z=`<svg role="img"') : controls.search(/var \w+=`<svg role="img"/);
const listEnd = controls.indexOf('libraries:[', a); let depth = 0, i = controls.lastIndexOf('extensions:[', listEnd) - 1;
const listStart = i; for (; i < controls.length; i++) { const c = controls[i]; if (c === '`') { i = controls.indexOf('`', i + 1); continue; } if (c === '{') depth++; if (c === '}' && --depth === 0) break; }
const listName = /(\w+)=$/.exec(controls.slice(0, listStart))[1];
const links = new Function(`${controls.slice(a, i + 1)}; return ${listName};`)();
const slim = (l) => l.map((e) => ({ name: e.name, url: e.url, author: e.authorName, hex: e.icon.hex, path: e.icon.path }));
fs.writeFileSync(path.join(out, 'links.json'), JSON.stringify({ extensions: slim(links.extensions), libraries: slim(links.libraries) }));
// Tabler icons used by the UI
const all = fs.readdirSync(A).filter((f) => f.endsWith('.js')).map(read).join('\n');
const ti = {};
for (const m of all.matchAll(/\(`(outline|filled)`,`([a-z0-9-]+)`,`\w+`,(\[\[.*?\]\])\)/g)) ti[m[2]] = [...m[3].matchAll(/d:`([^`]*)`/g)].map((d) => d[1]);
fs.writeFileSync(path.join(out, 'tabler.json'), JSON.stringify(ti));
// lazily loaded PDF libraries and stylesheets stay as they are
fs.mkdirSync(path.join(here, 'assets'), { recursive: true });
for (const f of fs.readdirSync(A)) if (/^(jspdf|svg2pdf|svgpath|typeof|rolldown|preload)|\.css$/.test(f)) fs.copyFileSync(path.join(A, f), path.join(here, 'assets', f));
console.log(Object.keys(i18n).length, links.extensions.length, links.libraries.length, Object.keys(ti).join(' '), fs.readdirSync(path.join(here, 'assets')).join(' '));
// top-level domains the Mastodon instance field accepts
const share = read(find(/^floatbuttons-/));
const tld = share.match(/JSON\.parse\(`(\["aaa".*?\])`\)/s)?.[1] ?? share.match(/`(\["aaa".*?\])`/s)[1];
fs.writeFileSync(path.join(out, 'tlds.json'), tld);
