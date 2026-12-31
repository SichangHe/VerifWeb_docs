#!/usr/bin/env python3
"""bugs.py TREE: plants each bug in TREE (WORK/new of setup.sh), one at a time, runs
Verus on the module changed, and reports whether Verus rejects it. A bug counts as
rejected only if Verus ran and found a verification error (not a type error).
Run as `python3 -I bugs.py TREE`, under the machine's memory limiter if there is one."""

import os
import re
import subprocess
import sys

BUGS = [
    ("difference 1: a far cell survives the 'wholly left' shortcut", "row",
     "if last_column < left_of && last_column <= LAST_COLUMN {",
     "if last_column < left_of {"),
    ("difference 2: a rebuilt cell row may become numbers", "row",
     "*self = Row::packed_or_cells(cells);",
     "*self = Row::from_cells(cells);"),
    ("difference 3: overflow at the last i32 column", "row",
     "let last_column = row_first_column + (packed.len() as i32 - 1);",
     "let last_column = row_first_column + packed.len() as i32 - 1;"),
    ("remove_cell keeps a row with no cells", "chunks",
     "        if empty {\n            let ghost middle = *self;",
     "        if empty && column == 0 {\n            let ghost middle = *self;"),
    ("a number of another style appended to a row of numbers", "row",
     "} else if *s == *style && column as i64 - *first_column as i64 >= 0 && (",
     "} else if column as i64 - *first_column as i64 >= 0 && ("),
]


def main():
    tree = os.path.abspath(sys.argv[1])
    env = dict(os.environ, RUSTC_WRAPPER="")
    env.setdefault("CARGO_TARGET_DIR", os.path.join(tree, os.pardir, "target"))
    accepted = 0
    for name, module, old, new in BUGS:
        path = os.path.join(tree, "base", "src", "sheet_data", module + ".rs")
        with open(path) as f:
            text = f.read()
        if text.count(old) != 1:
            sys.exit(f"{name}: the text to change is found {text.count(old)} times")
        try:
            with open(path, "w") as f:
                f.write(text.replace(old, new))
            run = subprocess.run(
                ["cargo", "verus", "focus", "-p", "ironcalc_base", "--",
                 "--verify-module", "sheet_data::" + module],
                cwd=tree, env=env, capture_output=True, text=True)
        finally:
            with open(path, "w") as f:
                f.write(text)
        out = run.stdout + run.stderr
        result = re.search(r"verification results:: (\d+) verified, (\d+) errors", out)
        rejected = run.returncode != 0 and result is not None and int(result[2]) > 0
        accepted += not rejected
        first = re.search(r"^error: (?!aborting).*\n\s*--> (\S+)", out, re.M)
        print(f"{'REJECTED' if rejected else 'NOT REJECTED'}: {name}")
        if result:
            print(f"    {result[0]}")
        if first:
            print(f"    {first[0].splitlines()[0]} at {first[1]}")
        if not result:
            print(out[-2000:])
    sys.exit(1 if accepted else 0)


if __name__ == "__main__":
    main()
