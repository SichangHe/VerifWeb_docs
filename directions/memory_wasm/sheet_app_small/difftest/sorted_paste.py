"""python3 -I sorted-paste.patch.py ENGINE_DIR: makes the loops over a clipboard visit the copied cells in order.

The pinned engine iterates two `HashMap`s to paste and to cut, so the same paste can give different workbooks (shared strings
in another order, for one) on two runs. Applied to both engines of the differential test, never to the app."""
import sys

path = sys.argv[1] + "/base/src/user_model/clipboard.rs"
source = open(path).read()
for old, new in [
    ("for (source_row, data_row) in clipboard {",
     "for (source_row, data_row) in clipboard.iter().collect::<std::collections::BTreeMap<_, _>>() {"),
    ("for (source_column, value) in data_row {",
     "for (source_column, value) in data_row.iter().collect::<std::collections::BTreeMap<_, _>>() {"),
]:
    assert source.count(old) >= 1, old
    source = source.replace(old, new)
open(path, "w").write(source)
