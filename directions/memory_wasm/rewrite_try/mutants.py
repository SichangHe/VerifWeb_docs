"""python3 mutants.py SITE: plants one bug per copy of rewrites/SITE-js into data/SITE/mutants/N, to see how many the random runs catch (see mutants.sh).
The bugs of the other sites are in rewrites/SITE-js/bugs.json: [what a visitor notices, file, old text, new text]
The rewritten sites are not published."""
import json, pathlib, shutil, sys
HN = [
    ("past month is 30 days, not 31", "pastMonth: 31", "pastMonth: 30"),
    ("typing keeps the old page number", "query: e.currentTarget.value, prefix: true, page: 0", "query: e.currentTarget.value, prefix: true"),
    ("stars are not saved", "            saveStarred(starred);", ""),
    ("1-point stories hide their points", "points > 0 && [", "points > 1 && ["),
    ("Enter does not switch to whole-word search", "if (e.keyCode === 13) setSettings({ prefix: false });", ""),
    ("story search asks for closer word matches", 'settings.type === "story" ? 7 : 1', 'settings.type === "story" ? 6 : 1'),
    ("unstar does nothing", "starred.delete(num)", "null"),
    ("Twitter share drops the title", '"&text=" + title', '"&text="'),
    ("theme switch inverted", 'e.currentTarget.checked ? "dark" : "light"', 'e.currentTarget.checked ? "light" : "dark"'),
    ("page number shown off by one", 'null, page + 1)', 'null, page)'),
]
site, root = sys.argv[1], pathlib.Path(__file__).parent
src = root / "rewrites" / f"{site}-js"
bugs = [(what, "app.js", old, new) for what, old, new in HN] if site == "hn" else json.loads((src / "bugs.json").read_text())
for n, (what, file, old, new) in enumerate(bugs):
    out = root / "data" / site / "mutants" / str(n)
    shutil.rmtree(out, ignore_errors=True); shutil.copytree(src, out)
    code = (out / file).read_text(); assert code.count(old) == 1, (what, code.count(old))
    (out / file).write_text(code.replace(old, new)); print(n, what)
