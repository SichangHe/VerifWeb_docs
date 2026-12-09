# prior work: automatic memory compression of Rust UI apps with verified equivalence

(authored by agents unless marked 🧑)

Companion to `prior_work.md` (which covers layout shrinking, Dargent, CompCert, CertiCoq-Wasm, Rust/Wasm size work); this file adds the Dec 8 framing.

🧑 Human, Dec 8, verbatim (speech transcript): "The first one was to automatically. Convert a web app written in Rust. And some sort of. Rust. UI framework. And, automatically compress that. Memory usage. The app needs to be somewhat complicated. So maybe we also. Target electron or Tauri, or something like that. And then we formally verify that. The memory optimized app. Does the same as the original app."

Method and caveats:
- Google Scholar: CAPTCHA on first query and on a retry; not bypassed, so no Scholar snippets
- Semantic Scholar API: 429 on every request
- sources used: web search, arXiv abstracts, publisher/author pages
- quote tags: [arXiv] = verbatim abstract; [WS] = text from web-search output, may be paraphrased, recheck before citing
- labels: A = automatic, V = verified/proven, M = memory-targeted; Y/N/P(artial)
- not covered: Prusti, Creusot, Kani papers (only recalled), Fiat, Isabelle Refinement Framework, product programs

## takeaway

- I found no work that is automatic + proves equivalence + reduces memory, for Rust or for UI apps (fact: none found; belief: the combination is new, Scholar recall unavailable)
- what would be new (inference):
  - an automatic layout/representation change (object inlining, field packing, niche use) applied to real Rust UI apps, each instance carrying a machine-checked proof that observable behavior is unchanged
  - the proofs must handle interior mutability (`Rc<RefCell<…>>`, signals), which the main automatic Rust-equivalence route, Aeneas, excludes
  - no mechanized semantics of a virtual-DOM/reactive framework exists, so "does the same" at the UI level has no off-the-shelf definition
- biggest risk (inference): in Tauri/Electron apps, most memory is the webview/renderer, which Rust-side compression does not touch; peer-reviewed footprint data is nearly absent

## closest works

1. Chen et al., "Dargent: A silver bullet for verified data layout refinement", POPL 2023, https://www.trustworthy.systems/publications/papers/Chen_LOKMJR_23.pdf
   - [WS] "Data descriptions in Dargent influence the generated definitions and proofs that constitute the compilation certificate between Cogent and the generated C code."
   - A=P (layouts hand-written), V=Y, M=P; Cogent, not Rust
2. Bruno et al., "Compiler-Assisted Object Inlining with Value Fields", PLDI 2021, https://dl.acm.org/doi/10.1145/3453483.3454034
   - [WS] "memory footprint reduction of up to 40% and reduced GC pause times of up to 35%"
   - A=P (developer marks value fields), V=N, M=Y; framework-heavy Java (Spark, Spring)
3. REM2.0, arXiv 2601.19207, https://arxiv.org/pdf/2601.19207
   - [WS] "automatic, annotation-free proofs of equivalence between original and refactored code"; built on Charon + Aeneas
   - A=Y, V=Y, M=N; refactorings, not layout changes
4. Lopes et al., "Alive2: bounded translation validation for LLVM", PLDI 2021, https://dl.acm.org/doi/pdf/10.1145/3453483.3454030
   - [WS] "fully automatic through the use of an SMT solver, and requires no changes to LLVM."
   - A=Y, V=P (bounded), M=N; no notion of changed data layout
5. Kim, Ryu, Hong, R2C2, arXiv 2611.18036
   - [arXiv] "validates C-to-Rust translation by proving in Rocq that the Rust program refines the C program"
   - A=P (AI-assisted proofs), V=Y, M=N; recipe could transfer
6. VERT, arXiv 2404.18852, https://arxiv.org/pdf/2404.18852
   - LLM proposes Rust, Kani proves equivalence to an oracle from rWasm (paraphrase of [WS])
   - A=Y, V=P (bounded), M=N; same propose-then-check loop
7. SWE-Opt, arXiv 2606.25530, https://arxiv.org/pdf/2606.25530
   - [WS] scores "peak memory (reduce the maximum memory used during execution)"; agent "must also preserve externally observable behavior."
   - A=Y, V=N (tests only), M=Y

## 1. footprint of Electron/Tauri/Rust-frontend apps

- Malavolta et al., "Electron vs. Web", QUATIC 2024, http://www.ivanomalavolta.com/files/papers/QUATIC_2024_2.pdf
  - [WS] "their Web-based counterparts tend to consume more energy and memory under various configurations."
  - only peer-reviewed Electron resource study found
- non-paper measurements (measure only)
  - empty window, Tauri 59.5 MiB vs Electron 86 MiB: https://wolinski.com/blog/tauri-vs-electron-ipc-memory.html
  - Windows 11, private bytes Tauri 142 MB vs Electron 149 MB: https://dawloom.com/blog/tauri-vs-electron-vs-wpf-benchmark/
  - Tauri memory grows with real use: https://github.com/tauri-apps/tauri/issues/5889
  - WebKitGTK helper processes hold much memory; sum all processes
- Rust/Wasm frameworks: Dioxus 1.66x baseline memory in a js-framework-benchmark run quoted at https://github.com/setjoin/setjoin/issues/618; "Leptos 40% less than Yew" is a blog claim of unknown method
- inference: Rust-side compression only reaches the app heap / Wasm linear memory, not the webview's fixed cost

## 2. automatic layout change and bloat (unverified)

- Dolby, Chien, "An Automatic Object Inlining Optimization and Its Evaluation", PLDI 2000, https://dl.acm.org/doi/10.1145/349299.349344
  - [WS] "optimizes class field layout to minimize code expansion."
  - A=Y, V=N, M=P
- Xu et al., "Finding Low-Utility Data Structures", PLDI 2010
  - [WS] "This disparity between the formation costs and accrued benefits of data structures is at the heart of much runtime bloat."
  - detection automatic, repair manual
  - related: Mitchell, Sevitsky OOPSLA 2007; Xu TOSEM 2015 http://web.cs.ucla.edu/~harryxu/papers/xu-tosem15.pdf
- rustc field reordering / niche optimization (rust-lang PR #70477, MCP #922)
  - [WS] "there's no formal proof of this and it's impossible to exhausively test, so we'd have to rely on convincing ourselves."
  - baseline any tool must beat; also unproven
- LLM memory optimizers: MARCO arXiv 2505.03906 (peak memory −1.2% avg, per [WS]); EffiBench-X arXiv 2505.13004; no proofs

## 3. verified refinement and equivalence

- Godlin, Strichman, "Regression verification: proving the equivalence of similar programs", STVR 2013, https://ofers.dds.technion.ac.il/publications/stvr12.pdf
  - [WS] "proving two versions of a program equivalent circumvents the problem of specifying what the program should do"
  - relies on similar structure; layout changes break it (inference)
- survey of Reve, SymDiff, RVT, ARDiff: arXiv 2207.14364
- LLM-Vectorizer, arXiv 2406.04693: LLM proposes, equivalence checker validates; speed, not memory
- Compiling by Proving, arXiv 2509.21793: optimizations from proofs, tested on Rust MIR; speed
- "A Refinement Methodology for Distributed Programs in Rust", https://dl.acm.org/doi/10.1145/3763119
  - [WS] "bottom-up refinement, which allows verifying efficient Rust implementations"
- "Verifying the Rust Standard Library", arXiv 2606.17374
  - [WS] "a refinement checking step that mechanically verifies that every behavior of the original code is also a behavior of the annotated version."

## 4. Rust verifiers, relevance to this idea

- Aeneas, Ho, Protzenko, ICFP 2022, arXiv 2206.07185
  - [arXiv] "We leverage Rust's rich region-based type system to eliminate memory reasoning for many Rust programs, as long as they do not rely on interior mutability or unsafe code."
  - inference: UI frameworks rely on interior mutability → main blocker
- RefinedRust, PLDI 2024, https://dl.acm.org/doi/10.1145/3656422
  - [WS] "a refinement type system—proven sound in the Coq proof assistant—with the goal of establishing foundational semi-automated functional correctness verification of both safe and unsafe Rust code."
  - layout-aware types; candidate for unsafe packed representations
- Gillian-Rust, arXiv 2403.15122
  - [arXiv] "split into powerful automated verification of safe Rust and targeted semi-automated verification of unsafe Rust."
- Verus, OOPSLA 2023: code re-typed inside `verus!`; manual proofs
- RustCompCert, arXiv 2602.07455: verified compiler for a Rust subset; no memory optimization

## 5. UI/reactive semantics

- no mechanized proof of virtual-DOM diff/patch correctness found; no verified Rust UI framework found
- "Reactive Semantics for UI Description Languages", arXiv 2508.13610
  - [WS] "mechanized the language and its semantics in the Rocq prover and built a prototype compiler"; compiler proof is future work
- React-tRace, arXiv 2507.05234: React Hooks semantics, not mechanized
- Willow, arXiv 2607.27074: type-and-effect system for render-based reactive programs
