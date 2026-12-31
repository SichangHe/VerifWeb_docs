"""python3 -I sorted-paste.patch.py ENGINE_DIR: makes the loops over a clipboard visit the copied cells in order.

The test fixes the order of the copied cells in both engines, so that runs can be compared.
Applied to both engines of the differential test, never to the app."""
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
