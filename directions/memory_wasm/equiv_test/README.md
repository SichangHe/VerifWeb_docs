# First test: is the smaller cell store the same as the original, proven?
(authored by agents unless marked 🧑)

Dec 24. Module: `sheet_data` of the spreadsheet engine IronCalc (commit 58279a3b), which stores all cells. Others wrote it, without a proof tool in mind.

## Result
**Passed, but not by its own rule.** The test asked for an unchanged original. Verus did not accept it unchanged, and some of our edits go beyond the list fixed in advance. So what is proven is an edited copy, linked to the real original only by tests. That is a milder form of the gap we criticize in [Agentic Verified Optimization](https://arxiv.org/abs/2610.30188), which proves a translated copy.

Within that limit: the edited original and our memory-saving version are both proven with Verus against one [statement](STATEMENT.md), fixed before the proofs began. For the functions proven in both, the same calls give the same answers, as far as the statement sees.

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

## Edits to the original beyond the list
- **No effect on what runs** (by reading): fields made public, constants wrapped for Verus, comparisons written differently, `+` and `-` moved into small functions that do only that.
- **Real rewrites of logic, covered only by tests:**
  - `displace_cells`: two filters and a loop became one pass
  - `permute_rows` and `columns_in_row` call other functions of the module than before
  - on a row left unsorted by an excluded column shift, the edited copy can answer differently from upstream
- To close the gap: prove each rewritten function equal to its old text, or have Verus support the original code (iterator chains, sorting). Not tried.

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
- An agent wrote the statement and the code that maps real values to it. See the attack below.

## Attack: can a wrong change get accepted? Yes, with the checks we had
A second agent got [15 noticeable changes](attack/ATTACK.md) past `new/verify.sh`. Only 1 needs bad intent; the rest are plausible mistakes. Two kinds matter most:
- **Code without a proof is part of the module:** iterators, `clone`, `==`, loading. A mistake there passes.
- **The proving agent owns too much:** it could drop a theorem, add an assumption, or write a translation that forgets information.

The repair: a small [checker](attack/check.py) that freezes what a person reviewed and bans risky constructs, and one frozen file for all public code that is not proven.
- It stops 14 of the 15. The honest version still passes, after a small change (`attack/facade_fix.patch`).
- **Still open:** the bytes of saved files (only a test guards them), and crashes or output through library calls that are not on the banned list.
- A person still reads and trusts about 1,070 lines, against about 1,700 lines of code in the module. That is a weak point: the proof saves little reading for a module this small.
