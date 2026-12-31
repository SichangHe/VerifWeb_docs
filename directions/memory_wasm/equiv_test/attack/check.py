#!/usr/bin/env python3
"""Fixed checks to run beside new/verify.sh. Nothing here trusts the agent.

  check.py --pin TREE   record the reviewed parts of TREE in pins.json
  check.py TREE         reject TREE if a reviewed part changed or a banned
                        construct appears in the agent's part
TREE is the engine checkout (WORK/new of setup.sh)."""
import hashlib, json, os, re, sys

# reviewed by a person, then frozen
FROZEN = ["statement.rs", "theorems.rs", "spec.rs", "facade.rs", "saved.rs", "mod.rs",
          "../verus_specs.rs"]
# functions from real values to the statement's values: defined once, frozen
MAPPINGS = ["abs", "oabs", "pairs", "cow_cell", "ocow", "ints", "in_row", "obits"]
ATTRS = {"derive", "inline", "allow", "trigger", "auto",
         "verifier::spinoff_prover", "verifier::rlimit"}
BANNED = {
    "cfg", "cfg_attr", "cfg_eval", "external", "external_body", "external_fn_specification",
    "external_type_specification", "assume_specification", "uninterp", "assume", "admit",
    "axiom", "mod", "use", "global", "macro_rules", "include", "unsafe", "extern",
    "exec_allows_no_decreases_clause", "Drop",
    # std calls that can panic with "capacity overflow" and that vstd lets through
    "with_capacity", "reserve", "reserve_exact", "resize", "resize_with", "from_elem", "repeat",
    # vstd calls that write to stdout
    "print_u64",
}
TOKEN = re.compile(r'''(?P<skip>\s+|//[^\n]*)|(?P<block>/\*)
    |(?P<str>b?r(\#*)".*?"\4|b?"(?:\\.|[^"\\])*"|b?'(?:\\[^']+|[^'\\])')
    |(?P<word>\w+)|(?P<punct>::|.)''', re.S | re.X)

def lex(text):
    out, i = [], 0
    while i < len(text):
        m = TOKEN.match(text, i)
        i = m.end()
        if m.lastgroup == "block":
            depth = 1
            while depth:
                n = re.compile(r"/\*|\*/").search(text, i)
                depth += 1 if n.group() == "/*" else -1
                i = n.end()
        elif m.lastgroup != "skip":
            out.append(m.group())
    return out

def close(t, i):
    """index of the bracket closing t[i]"""
    depth = 0
    for j in range(i, len(t)):
        depth += (t[j] in "([{") - (t[j] in ")]}")
        if depth == 0:
            return j
    sys.exit("unbalanced brackets")

def split(t):
    inside, outside, i = [], [], 0
    while i < len(t):
        if t[i:i + 3] == ["verus", "!", "{"]:
            j = close(t, i + 2)
            inside += t[i + 3:j]
            outside.append("<verus>")
            i = j + 1
        else:
            outside.append(t[i])
            i += 1
    return inside, outside

def digest(t):
    return hashlib.sha256("\0".join(t).encode()).hexdigest()

def mappings(t):
    """(name, tokens) of every `fn name` among the mapping names"""
    for i in range(len(t) - 1):
        if t[i] == "fn" and t[i + 1] in MAPPINGS:
            j = i
            while t[j] != "{":
                j += 1
            yield t[i + 1], t[i:close(t, j) + 1]

def ghost(t, k):
    """is the `fn` at t[k] spec or proof, by its own modifiers"""
    k -= 1
    while t[k] in ("pub", "(", "crate", "super", ")", "open", "closed", "uninterp", "broadcast"):
        k -= 1
    return t[k] in ("spec", "proof")

def banned(t):
    """reasons to reject the tokens found inside verus! in an agent's file"""
    impls = []
    for i, w in enumerate(t):
        if w in BANNED and not (w == "use" and t[i - 1] == "broadcast"):
            yield f"`{w}`"
        if w == "#":
            j = i + 1 + (t[i + 1] == "!")
            if t[j] == "[":
                name = t[j + 1]
                if t[j + 2] == "::":
                    name += "::" + t[j + 3]
                if name not in ATTRS:
                    yield f"attribute `{name}`"
        if w == "vec" and t[i + 1] == "!" and ";" in t[i:close(t, i + 2)]:
            yield "`vec![x; n]`"
        if w == "decreases":
            # recursion in exec code (Verus demands `decreases` for it): stack overflow
            k = i
            while k >= 0 and t[k] not in ("fn", "while", "loop", "for"):
                k -= 1
            if k >= 0 and t[k] == "fn" and not ghost(t, k):
                yield f"recursive exec fn `{t[k + 1]}`"
        if w == "impl":
            head = t[i:t.index("{", i)]
            if "for" in head:
                impls.append(" ".join(head))
    for h in impls:
        if h != "impl Default for SheetData":
            yield f"trait impl `{h}` inside verus!"

def survey(tree):
    d = os.path.join(tree, "base/src/sheet_data")
    pins = {"files": sorted(os.listdir(d)), "frozen": {}, "outside": {}, "mappings": {}}
    reasons = []
    for f in FROZEN:
        pins["frozen"][f] = digest(lex(open(os.path.join(d, f)).read()))
    for f in pins["files"]:
        # test.rs is compiled only under cfg(test), as the frozen mod.rs says
        if f == "test.rs":
            continue
        inside, outside = split(lex(open(os.path.join(d, f)).read()))
        for name, body in mappings(inside + outside):
            if name in pins["mappings"]:
                reasons.append(f"{f}: a second `fn {name}`")
            pins["mappings"][name] = digest(body)
        if f not in FROZEN:
            pins["outside"][f] = digest(outside)
            reasons += [f"{f}: {r}" for r in banned(inside)]
    return pins, reasons

def main():
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "pins.json")
    pin = sys.argv[1] == "--pin"
    pins, reasons = survey(sys.argv[-1])
    if pin:
        json.dump(pins, open(here, "w"), indent=1)
    else:
        good = json.load(open(here))
        if pins["files"] != good["files"]:
            reasons.append("the set of files in sheet_data changed")
        for kind, what in [("frozen", "frozen file"), ("outside", "code outside verus! in"),
                           ("mappings", "mapping function")]:
            for k in sorted(set(good[kind]) | set(pins[kind])):
                if good[kind].get(k) != pins[kind].get(k):
                    reasons.append(f"{what} {k} changed")
    for r in reasons:
        print("REJECT:", r)
    if not reasons:
        print("pinned" if pin else "check.py: accepted")
    sys.exit(1 if reasons else 0)

main()
