# First test: is the smaller cell store the same as the original, proven?
(authored by agents unless marked 🧑)

Dec 24. Module: `sheet_data` of the spreadsheet engine IronCalc (commit 58279a3b), which stores all cells. Others wrote it, without a proof tool in mind.

## Result
**Mostly yes.** The original and our memory-saving version are both proven with Verus against one [statement](STATEMENT.md), fixed before the proofs began. For the functions proven in both, the same calls give the same answers, as far as the statement sees.

| | original ([report](old/PROOF_OLD.md)) | smaller version ([report](new/PROOF_NEW.md)) |
|---|---|---|
| Verus | 255 verified, 0 errors | 264 verified, 0 errors |
| rerun by a second agent from a fresh copy | same | same |
| bugs planted by the second agent | 4 of 4 rejected | 3 of 3 rejected |
| random calls against upstream | 3,300,000, no difference | 1,200,000, then 400,000 on the final code, no difference |

## Why it was worth it
Writing the statement and comparing showed 5 differences between the original and our earlier version, which had passed 957,621 random operations. 3 are fixed; 2 are accepted (cells come back as copies, debug text differs).

## What is not proven
- **The edits to the original.** Verus did not take it as it was. The edits are loops for chained calls, helpers for arithmetic that may overflow, public fields and a few more. They are only tested.
- `cells` and `cells_in_row_between` (they return iterators), the code that saves and loads a sheet, and thin wrappers around `set_row`, `clone` and `eq` in the smaller version.
- Speed, memory, clean-up order, debug text.
- That a sheet read from a file is well formed. The proofs start from an empty sheet.

## Exceptions a person must accept
- Column shifts that leave the 32-bit range: excluded by the statement.
- `permute_rows` with an `order` of more than 2^32 entries: **the statement is wrong there**. The smaller version follows the statement, so it differs from the original. Needs 16 GiB, so it cannot happen in a browser.
- In debug builds the original stops on some overflows where the smaller version goes on.

## Cost
- About 2.3 and 2.9 hours of one agent each, much of it waiting for the shared build queue.
- Original: about 8 added lines per line of code. Smaller version: 2.7 lines of proof and specification per line.
- One case needs more memory after the fixes: a label column deleted beside number columns, 12 to 19 MB per 100,000 rows. The others are unchanged.

## What this does not show
- We knew this module and our storage forms came from it, so nothing about other apps.
- An agent wrote the statement and the code that maps real values to it. Another agent is attacking exactly that.
