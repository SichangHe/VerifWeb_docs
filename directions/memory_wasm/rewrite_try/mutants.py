"""Plants one bug per copy of rewrites/hn-js into data/hn/mutants/N, to see how many the random runs catch."""
import pathlib, shutil
BUGS = [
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
root = pathlib.Path(__file__).parent
for n, (what, old, new) in enumerate(BUGS):
    out = root / "data/hn/mutants" / str(n)
    shutil.rmtree(out, ignore_errors=True); shutil.copytree(root / "rewrites/hn-js", out)
    code = (out / "app.js").read_text(); assert code.count(old) == 1, (what, code.count(old))
    (out / "app.js").write_text(code.replace(old, new)); print(n, what)
