# Translating a website's bundled JS into Rust (then Wasm) before memory optimization
(authored by agents unless marked 🧑)

🧑 idea, verbatim: "Another research idea is to take the bundled JS of a website and automatically transform it into Rust, before our memory usage optimization. Maybe we even make a PL"

🧑 earlier idea it builds on: "What if we optimize for minimum memory usage? ... Can we rewrite it in Rust? And have some sort of automatic optimization that we formally verify to preserve the functionality of the app ... compile that to WebAssembly ... Maybe we let agents rewrite existing open source websites from JavaScript to Rust. But then that would cause reviewers to question whether we just omitted some functionalities."

Labels: fact = stated by a cited source or measured by me; inference / opinion = mine; "?" = I don't know.
Sources were retrieved 2026-11-29 by subagents. Quotes marked (s) passed through a summarizing fetch tool and may be slightly off; re-check them at the URL before citing in a paper.
Scratch notes with more quotes: not committed; ask if needed.

## Takeaways

1. Nobody translates real-website JS to Rust today (fact, as far as our search reached). Prior JS-to-native/Wasm work splits in two (inference):
   - embed a JS engine in Wasm (Javy, StarlingMonkey): accepts all JS, costs MBs, saves no memory
   - restrict the language (Static TypeScript, AssemblyScript, typed Static Hermes): small footprint, but rejects existing code
   - so "full real JS → lean Rust" sits exactly in the gap neither side covers; that is the novelty and the risk
2. The memory win of translation alone is small or negative (inference from our measurement, measure.md):
   - at 10k TodoMVC items React's JS heap was 23 MB of 150 MB renderer (15%); the DOM (Blink GC) was 88 MB (58%)
   - translation can at most remove part of that 15%, and Rust/Wasm frameworks used 34–50 MB *more* than React
   - so the win must come from the later optimization, which translation only enables (by giving static types and layouts)
3. Real bundles look less dynamic than the 2010 literature suggests (fact for 3 bundles I scanned; inference beyond):
   - zero `eval`, `new Function`, `with` in Excalidraw, React TodoMVC, react-dom
   - but ~4–5% of property accesses use computed keys, and there are `Proxy`, `Reflect`, `delete`, `for-in`, dynamic `import()`
4. "Did we omit functionality?" has no proof-level answer for web apps (fact: none found). The best current checks are differential tests and replayed user sessions; a 2026 study shows such checks miss many bugs.
5. Recommendation (opinion): option (b)/(c) hybrid — translate only a typed, data-heavy subset with verified layout optimization, keep the rest as JS. Option (a) is a multi-year engineering project whose memory payoff is unproven.

## 1. Prior JS/TS → native / Wasm compilers

Two families; neither yields memory-lean code from unmodified JS.

Engine-in-Wasm (full JS, no memory win):
- Javy (Bytecode Alliance), https://github.com/bytecodealliance/javy (s): "Javy takes your JavaScript code, and executes it in a WebAssembly embedded JavaScript runtime." "The default static linking produces modules that are at least 869 KB in size."
- StarlingMonkey / ComponentizeJS (SpiderMonkey in Wasm), https://github.com/bytecodealliance/ComponentizeJS (s): "The total embedding size is around 8MB." StarlingMonkey "is used in production for Fastly's JS Compute platform" (https://github.com/bytecodealliance/StarlingMonkey)
- inference: these ship a full interpreter + GC; heap per object is no better than V8's

AOT compilers of (near-)full JS:
- Porffor, https://porffor.dev/ (s): "Porffor is a 100% AOT compiled JS engine/runtime. There is nothing interpreted or compiled just-in-time." "Porffor is alpha and still has a lot to do". Memory claim (vendor): "Porffor is an order of magnitude more memory efficient than other runtimes." Targets servers/CLIs, not DOM apps.
- Static Hermes (Meta), https://github.com/facebook/hermes: "The `shermes` tool compiles JavaScript ahead of time all the way to native code, with no interpreter involved." Typed mode: "This is under active development and not ready for use." It needs a sound type system: "TypeScript is less friendly to static compilation than Flow because its typing is structural, and it is unsound in more places." Rejects `with` ("with statement is not supported") and dynamic `import()` (doc/Features.md). No memory numbers found.
- Hop.js / Hopc (Serrano), Scholar snippet: "we propose Hopc, an AOT compiler for JavaScript…" (keynote 2022); coverage and memory not obtained (ACM pages blocked)

Restricted languages (small, but not existing code):
- Static TypeScript / MakeCode (Moskal, Ball, de Halleux, MPLR 2019), https://makecode.com/language: "Static TypeScript has _nominal typing_ for classes"; excludes "`eval`, the `with` statement, `for ... in` statements"; "The execution time, RAM and flash consumption of PXT code is as a rule of thumb 2x of compiled C code"; objects are "half the one you get in a dynamic VM". Runs "on devices with as little as 16 kB of RAM" (https://www.microsoft.com/en-us/research/publication/static-typescript-an-implementation-of-a-static-compiler-for-the-typescript-language/)
  - inference: the only memory-ratio evidence found; it says a typed subset halves object size vs a dynamic VM
- AssemblyScript, https://www.assemblyscript.org/concepts.html: "it is unlikely that existing TypeScript code can be compiled by the AssemblyScript compiler"; "there is no `any` or `undefined`"
- Prepack (JS→JS partial evaluator): "This repository was archived by the owner on Feb 12, 2022." (https://github.com/facebook/prepack)
- Closure Compiler ADVANCED mode is the closest "contract" precedent: it assumes code avoids dynamic features, https://developers.google.com/closure/compiler/docs/limitations: "In general, using the dynamic features of JavaScript will prevent correct static analysis on your code."

Not found: any JS→Rust compiler or paper (search: GitHub + 5 Scholar queries).

## 2. Automated / LLM translation into Rust and how correctness is checked

Almost all checks are test-based; the strongest are bounded.
- C2Rust: output is unsafe Rust. Immunant (s): "Up until now, C2Rust has only been able to translate C to unsafe Rust that is no safer than the original input C code." https://immunant.com/blog/2023/03/lifting/
- DARPA TRACTOR, https://www.darpa.mil/research/programs/translating-all-c-to-rust: "The TRACTOR program aims to automate the translation of legacy C code to Rust." Evaluation is by MIT Lincoln Lab test batteries (inference: tests, not proofs)
- VERT (Yang et al., Kroening), https://arxiv.org/abs/2404.18852: "readable Rust transpilations with formal guarantees of correctness"; checks LLM output against an oracle made by compiling the source to Wasm and lifting it (rWasm), using property-based testing and bounded model checking
  - inference: this Wasm-oracle trick is language-agnostic and the most relevant technique for JS
- Fluorine (Eniser et al.), https://arxiv.org/abs/2405.11514: best model translated "47% of our benchmarks"; check = cross-language differential fuzzing (s)
- Syzygy, https://arxiv.org/abs/2412.14234: "the largest automated and test-validated C to safe Rust code translation achieved so far" (Zopfli, ~3k LOC (s))
- Oxidizer (Go→Rust, PLDI 2025), https://arxiv.org/abs/2412.08035 (s): "an average of 73% of functions successfully validated for I/O equivalence", using I/O recorded from the Go project's own tests
- R2C2, https://arxiv.org/abs/2611.18036: refinement proofs at LLVM IR level (s); strongest check found, not read in full
- warning, "Re-Testing LLM-Based C-to-Rust Translations Against Their Original C", https://arxiv.org/abs/2611.23839: "we find 160 defects, 93 of them outright errors on ordinary inputs." "A success rate is only as good as its check."
- JS/TS/Python → Rust: no dedicated work found. RepoTransBench (s): "Python→Rust performs between 1.2-26.3%" (https://arxiv.org/html/2412.17744)

Web apps, "nothing omitted": nothing proves it (fact: not found).
- user-session-based testing (Elbaum et al.), Meticulous (replays recorded sessions on old and new versions, diffs DOM and pixels; https://github.com/alwaysmeticulous/report-diffs-action), traffic shadowing
- inference: all cover only exercised behavior; unexercised features stay unchecked

## 3. Languages aimed at small memory on Wasm (precedent for "make a PL")

Every small-output language drops JS dynamism; none accepts existing JS (inference from all below).
- MoonBit, https://www.moonbitlang.com/blog/first-announce (s): "Moonbit aims to be the Wasm-first language"; "tiny Wasm output"; own GC on linear memory or WasmGC. Vendor sizes on micro-programs only, e.g. 182 bytes vs Rust "about 12 kB" (https://www.moonbitlang.com/blog/js-string-builtins)
- Grain, https://grain-lang.org/: "compiles directly to WebAssembly"; Roc, https://roc-lang.org/faq.html: "compile only to very low-level targets like machine code and WebAssembly"; neither publishes memory numbers
- Virgil, https://github.com/titzer/virgil: "whole-program optimizations that achieve great performance and small binaries"; programs "consume just kilobytes of memory at runtime"
- WasmGC languages (Kotlin/Wasm, Dart): V8, https://v8.dev/blog/wasm-gc-porting: "we need no memory management code at all—neither a GC nor `malloc/free`—in the Wasm"; but "with a WasmGC port you may end up considering compromises in semantics in return for efficiency." Third-party reports (unverified) put Kotlin/Wasm output at ~2.3x Kotlin/JS gzipped
- novelty gap (opinion): no language has memory footprint as its stated, measured objective with a verified layout optimizer; that is where a new PL could stand

## 4. Feasibility

### 4.1 What bundled JS contains

Fact, my scan (acorn parse, 2026-11-29; script and counts not committed):
- Excalidraw main chunk (1.9 MB): 54.9k property accesses, 2.5k with computed non-literal keys (4.6%); 8.8k functions; 9.0k object literals; 105 classes; 6 `new Proxy`; 21 `Reflect`; 54 `delete`; 55 `for-in`; 71 dynamic `import()`; ~1k DOM/web API member uses; 0 `eval`, 0 `new Function`, 0 `with`
- React TodoMVC bundle (237 KB): 6.5k accesses, 328 computed (5.0%); 0 `eval`/`with`
- react-dom production (132 KB): 3.6k accesses, 185 computed (5.1%); 0 `eval`/`with`
- limits: 3 bundles; `Object.defineProperty` not counted; minified code hides intent

Literature:
- Richards et al., ECOOP 2011 (https://janvitek.org/pubs/ecoop11.pdf): "Over 82% of the top 100 pages use eval, and 50% of the remaining 10,000 pages do as well." "Any ahead-of-time analysis, to remain sound, is forced to make pessimistic assumptions about the impact of dynamically created code."
  - inference: data is 2011, before bundlers and CSP; my scan suggests modern app bundles use eval far less, but ads/analytics scripts may differ (?)
- Richards et al., PLDI 2010 (https://sss.cs.purdue.edu/projects/dynjs/pldi275-richards.pdf): "Libraries often change JavaScript's builtin prototypes"; "Across all traces only 81% of callsites are monomorphic."; "no more than 61% of the defined functions are live, with a median of 35% live"
- Laursen, Xu, Møller, PLDI 2024 (https://doi.org/10.1145/3656424): "existing state-of-the-art analyses for JavaScript mostly ignore these operations [dynamic property accesses] although it results in missed call edges and aliasing relations"; with their fix "average analysis recall is improved from 75.9% to 88.1%"
  - inference: even the best static analyzer misses ~12% of call edges, so a sound whole-bundle translation needs a dynamic fallback

What can be translated statically (inference):
- easy: app data models (plain objects with stable shapes), pure functions, arithmetic, typed arrays
- hard: framework runtimes (React's fiber, hooks, closures-as-state), computed-key objects used as maps (→ `HashMap`, fine), `Proxy`-based reactivity (MobX/Vue), prototypes mutated at runtime
- must stay JS or call out: DOM/web APIs (~1k sites in Excalidraw), dynamic `import()` chunks, third-party scripts, `eval` where present

### 4.2 Does the memory win survive?

Probably not from translation alone (inference from measure.md, TodoMVC only):
- upper bound = JS heap share of renderer: React at 1k items 4.1/53.7 MB (8%), at 10k items 23.0/150.2 MB (15%), at 30k 64.8/383.1 MB (17%)
- DOM (Blink GC) at 10k: 87.5 MB, unchanged by translation since the Rust app builds the same DOM
- where savings could come from inside that 15%:
  - per-object header: V8 object = "map + properties + elements" 3 tagged slots, ~12 B compressed (secondhand: https://jayconrod.com/posts/52/a-tour-of-v8-object-representation); a Rust struct has none
  - per-field: 4 B tagged slot, doubles boxed unless in a packed field; Rust can use exact widths (u8, u16)
  - closures: each JS closure is a heap object with a context; Rust closures can be stack values or zero-sized
  - dead code: PLDI 2010's median 35% live functions suggests much loaded code never runs; compiled code size, not heap
  - Static TypeScript's "half" object size vs a dynamic VM is the only external estimate
- costs that eat the win: Wasm linear memory never shrinks (measure.md: 12–19 MB allocator slack at 10k items); JS↔Wasm glue objects; a Rust framework's per-item state (3–5 KB/item measured) exceeds React's
- ? for data-heavy apps (editors, grids, maps) the JS heap share may be much larger; untested. That is the case worth measuring first, e.g. Excalidraw with a large scene

### 4.3 Showing nothing was omitted

Best available, in increasing strength (inference):
1. run the site's own test suite against both versions (Oxidizer-style)
2. replay recorded user sessions on both, diff DOM, network and storage (Meticulous-style); cover with coverage of original JS to show which code was exercised
3. differential fuzzing of translated modules against the original JS (Fluorine-style)
4. per-module equivalence via a shared semantics: VERT-style oracle, or translation validation, for the restricted subset only
- argument to reviewers (opinion): report coverage of the original bundle that the checks exercised; any unexercised code is flagged as unchecked, not silently dropped
- formal proof for full JS is out of reach: no machine-checked semantics of modern JS exists (vlm41_jssem/REPORT.md), and advisor Ramesh (Nov 19): building a JS verifier "feels like it would be a difficult project"

## 5. Options

### (a) Translate the full bundled JS
- closest prior work: Porffor, Static Hermes (AOT full JS); Hopc; LLM translators (VERT, Syzygy) for other languages
- new: target is memory-lean Rust for browser apps, including the framework runtime
- evaluation: real sites (TodoMVC, Excalidraw); memory vs original; session replay + tests for equivalence
- verifiable: little; only per-function bounded checks; full semantics missing
- risk (opinion): high; dynamic fallbacks (an embedded interpreter) erase the memory gain, and the framework runtime is the largest part

### (b) A JS/TS subset or new language that compiles to memory-lean Rust
- closest prior work: Static TypeScript (subset, 2x C, half-size objects), AssemblyScript, typed Static Hermes, MoonBit/Virgil (small-output languages)
- new: memory as the explicit objective, plus a verified layout optimizer (bridge to prior_work.md: Dargent-style refinement, but chosen automatically)
- evaluation: port apps (hand or LLM) into the subset; compare memory with JS and with idiomatic Rust; count rejected constructs on real bundles
- verifiable: most; a small language with a mechanized semantics lets you prove the optimizer and the compilation to Rust/Wasm (CertiCoq-Wasm precedent)
- risk: "Maybe we even make a PL" becomes a PL paper; earlier human filter said avoid "too PL" framings for these advisors (vlm41_jssem/REPORT.md); and it does not process existing websites

### (c) Translate only data-heavy parts
- closest prior work: Closure ADVANCED contract; Wasm hot-path offloading in practice (e.g. Figma-style); no paper found that does it automatically for memory
- new: automatically pick the modules whose objects dominate the JS heap (heap-snapshot driven), translate them to Rust structs with optimized layout, keep the UI/framework in JS
- evaluation: data-heavy open-source apps (Excalidraw, spreadsheet/grid, map viewer); memory per data item before/after; equivalence by differential testing at the module boundary (narrow interface makes it tractable)
- verifiable: the layout optimization and the module equivalence for a typed subset; the boundary is small enough for translation validation
- risk: needs data-heavy apps where the JS heap is large; unmeasured (?)

Recommended first step (opinion): heap-snapshot a few data-heavy JS apps to measure how much of renderer memory is app-data objects. If it is below ~20%, options (a) and (c) cannot pay off and only (b)'s language story remains.

## Summary for the human

No one translates real website JavaScript into Rust today; existing tools either embed a whole JS engine (full compatibility, no memory saving) or accept only a restricted typed subset (small, but existing code must be rewritten). Our own measurements suggest translation by itself would not save much memory: in a React to-do app the JavaScript heap was only 8–17% of the tab's memory, while the page's DOM was over half, and the translation would keep the same DOM. The Rust/Wasm frameworks we measured even used more memory than React. So any win has to come from the memory optimization that typed Rust makes possible, for example dropping per-object headers and narrowing fields; a typed TypeScript subset reportedly halves object size versus a dynamic engine. The three modern bundles I scanned contained no eval at all, but about 5% of property accesses use computed names, plus proxies and dynamic imports, so a sound whole-bundle translation still needs a dynamic fallback. Showing that nothing was omitted can only be done by tests and replayed user sessions today; a 2026 study found 160 bugs that such checks had missed in LLM C-to-Rust tools. A full formal proof is out of reach because no machine-checked semantics of modern JavaScript exists. Of the three options, translating only the data-heavy modules, or defining a small language that compiles to memory-lean Rust, are the ones where formal verification is realistic. I recommend first measuring how much memory app data takes in a few data-heavy web apps, because that number decides whether any of this can pay off.
