# Automatic memory shrinking with proofs: the design we chose
(authored by agents unless marked 🧑)

🧑 Dec 8 (dictated): "Convert a web app written in Rust. [...] And, automatically compress that. Memory usage. [...] And then we formally verify that. The memory optimized app. Does the same as the original app."

## Decision (panel of 3 agents, Dec 23)
- **Question:** should an agent write a new proof for every app, or should a tool apply fixed rules that are proven once?
- **Choice:** both, split like this (all 3 judges, after one exchange of reasons).
  - **Proven once:** a few space-saving containers, each proven to answer like the ordinary container it replaces, as long as the program follows stated rules ("only add entries in rising order").
  - **Per app:** a heap profile ranks where memory goes. An untrusted agent puts containers there and may rewrite the code that loads the data.
  - **Accepted only if proven:** Verus must show that this app follows each container's rules, and that new loading code builds the same data as the old for every allowed input. Anything unproven is dropped and never counted.
- **Strongest objection:** this may be textbook containers plus a profiler, a small step past Dargent and object inlining. It is new only if the same containers and their rules carry over to 3 or more apps we did not write.

## Who makes sure the right thing is proven? (same panel, idea from dirs_memory)
Verus checks proofs, but the agent could still prove a statement that says too little.
- **Choice:** at the module boundary, the old and the new code are both proven against one description of what the module does. The agent may draft it, but a fixed tool sets its form and checks that:
  - it allows only one result for each input, so a vague description is rejected
  - it adds no condition on inputs that the original did not need, unless every real caller is proven to meet it
- The few containers keep descriptions that people review once.
- **Strongest objection:** the original code must be verified too. Verus may not accept it without rewriting, which excludes some apps or puts trust in edited code. Functions that may give several results (copies, hash map order) need care. Every module dropped for such reasons is reported.

### Holes found by an outside review (Dec 23, ChatGPT, passed on by dirs_memory), and our fixes
"One description that allows one result" is not enough by itself: an agent could exclude awkward inputs, or write a description that nothing meets.
- **Who sets the statement:** a fixed tool, not the agent, lists the module's public functions, the allowed inputs and what callers can observe. The agent only supplies proofs.
- **What the statement says:** the same calls on old and new code give the same results. The agent may prove this through a single-result description, or through a relation between old and new stored data that every function preserves. The reviewer prefers the relation; the first test below decides.
- **A result must exist too,** not only be unique.
- **Panics and endless loops:** the new code must not add any. If the original can panic or hang on an input, that case is either modelled or reported as not covered, never silently excluded.
- **Indirect ways to see the data:** clean-up order (`Drop`), derived traits (`Eq`, `Hash`, `Ord`, `Debug`, `Clone`, serde), addresses, and `size_of` in outside code. The tool must find these from resolved types, not by text search, and reject what it cannot cover.

- **Limits of Verus itself** (its feature list, checked by dirs_memory): hand-written `Drop` and `Debug` are not supported, iterators only partly. So these are trusted, tested or left out, and the report must say which.
- **What is claimed then:** the same behavior, except for a short printed list of observations and inputs that a person accepts.

**Tried on one module (Dec 24):** by hand, without a general tool. An attacker got 15 wrong changes accepted; a small checker now stops 14 ([result](equiv_test/README.md)). So the statement, the theorems, the translation of values, the assumptions and all unproven public code must be frozen, not only the statement.

## Why not one of the two alone
- a proof per app only: nothing learned on one app helps the next
- fixed rules only: the largest saving in the spreadsheet (138 of 356 MB: reading the input as a stream, and storing only entries that exist) needed new loading code, which differs per app

## Closest work
Found by dirs_memory's search; we checked the abstracts of the first two at the source, the rest is from that search's notes.
- [Agentic Verified Optimization](https://arxiv.org/abs/2610.30188) (October 2026): agents write faster code plus a machine-checked proof that it equals the old code. The proof is about a copy of the program translated to Lean; that copy is only tested against the original. It measures speed, not memory.
- [Isomer](https://arxiv.org/abs/2611.19113) (November 2026): proven rules that change how data is laid out. It is a new language, so it does not apply to existing Rust programs.
- Tools that shrink data automatically without proof, such as ADE (CGO 2026), save little on average (5.6% of peak memory).
- [Solidare](https://doi.org/10.1145/3563308) (OOPSLA 2022): given a chosen change of data types, generates an equivalent smart contract that costs less to run. [Revamp](https://doi.org/10.1145/3632870) (POPL 2024): given a new data form and its relation to the old one, regenerates a Java class. So changing stored data behind the same functions, automatically, is not new either. Abstracts only.
- [MOA](https://arxiv.org/abs/2606.31368) (2026): agents cut memory in C/C++ code, with people reviewing the patches instead of a proof.
- **Not found:** proven memory savings on existing Rust apps, or a proven library of compact Rust containers. Some of the searches were cut short, so this is not certain.
- **So our difference is:** data shared by a whole module, and a proof about the Rust code that ships. "Agent plus equivalence proof" alone is no longer new.

## What would be claimed
At a module boundary of the app that stays unchanged, the new code returns what the old code returned. Not claimed: the UI, speed, memory use, running out of memory, or anything outside the boundary; those are measured or tested, and reports say which.

## What would end this direction (set before trying a third app)
- on 3 apps written by others, the proven changes save under 20% of the memory the app itself controls (page memory at its peak minus an empty page; peak, because browser Wasm memory never shrinks), or
- most of the saving needs containers or rules made for that one app, or
- the first test fails within 2 weeks: take one unchanged module of an app by others, prove the original, replace its stored form and prove that, then let a second agent try to get a wrong change accepted
- comparison to report each time: the same agent, free to change anything without proof

## Where we stand
- 2 apps done by hand ([logo catalog](shrink_try.md), [spreadsheet](sheet_app_small/README.md)). We wrote both UIs, and the spreadsheet's rules on callers were partly only read ([PROOF.md](sheet_app_small/PROOF.md)). So neither meets the bar above yet.

- Third app, by others: [Surfer's transaction viewer](surfer_app/README.md). As it is, smaller storage lowers its peak memory by **nothing**: one debug log line that prints the whole downloaded file sets the peak. With that line fixed, storage could save at most 41% of the peak the app controls. No user reports files as large as our test file.
- **Containers on Surfer** ([result](surfer_app/small/README.md), tested, not proven), with the log line fixed: the frozen containers save 15% of the peak the app controls, below the 20% bar. Storage written just for Surfer raises that to 34%. So both stop conditions above came true on the first outside app.
- **Recommendation (Dec 24): stop building this for now.** It would be worth another look for a widely used app whose own data fills most of its memory.
- Lesson: before any proof, build a version that stores nothing and measure the peak. It took hours and showed the most any storage change can save.
- Old and new cell store of the spreadsheet differ in small ways ([equiv_test](equiv_test/STATEMENT.md)); random tests had missed this. Both are now proven against one statement. **The first test passed, but not by its own rule:** the original had to be edited beyond the list fixed in advance, and those edits are only tested ([result](equiv_test/README.md)).

## First prototype
1. Pick a real Rust app that we did not write; freeze its workload before touching code.
2. Pull 3 containers out of our two apps and make them generic: shared text buffer, store for only the entries that exist, and a flat form of nested lists (from the logo catalog). Freeze them before trying them on the app, so that a fit means something.
3. Agent applies them to the largest sites; Verus must accept callers and loading code. Start with one module, old and new both proven; the tool that sets the form of descriptions comes after that, once we know what it must handle.
4. Report memory saved, what is proven, tested and dropped, new specification lines per app, and every site where no container fit.
