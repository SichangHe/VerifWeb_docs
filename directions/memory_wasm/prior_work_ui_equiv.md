# prior work: automatic memory compression of Rust UI apps with verified equivalence

(authored by agents unless marked 🧑)

Companion to `prior_work.md` (which covers layout shrinking, Dargent, CompCert, CertiCoq-Wasm, Rust/Wasm size work); this file adds the Dec 8 framing.

🧑 Human, Dec 8, verbatim (speech transcript): "The first one was to automatically. Convert a web app written in Rust. And some sort of. Rust. UI framework. And, automatically compress that. Memory usage. The app needs to be somewhat complicated. So maybe we also. Target electron or Tauri, or something like that. And then we formally verify that. The memory optimized app. Does the same as the original app."

Method and caveats:
- Google Scholar: CAPTCHA solved (headed Chrome on Xvfb, reCAPTCHA image round); 10 queries, see "Scholar pass" section
- Semantic Scholar API: 429 on every request
- sources used: web search, arXiv abstracts, publisher/author pages
- quote tags: [arXiv] = verbatim abstract; [src] = checked verbatim against the original page/PDF; [unchecked] = from a search excerpt, original not reachable (ACM 403), may be paraphrased
- labels: A = automatic, V = verified/proven, M = memory-targeted; Y/N/P(artial)
- not covered: Prusti, Creusot, Kani papers (only recalled), Fiat, Isabelle Refinement Framework, product programs

## takeaway

- I found no work that is automatic + proves equivalence + reduces memory, for Rust or for UI apps (fact: none found, incl. 10 Scholar queries; belief: the combination is new)
- what would be new (inference):
  - an automatic layout/representation change (object inlining, field packing, niche use) applied to real Rust UI apps, each instance carrying a machine-checked proof that observable behavior is unchanged
  - the proofs must handle interior mutability (`Rc<RefCell<…>>`, signals), which the main automatic Rust-equivalence route, Aeneas, excludes
  - no mechanized semantics of a virtual-DOM/reactive framework found (Madsen et al. ECOOP 2020 give a React/virtual-DOM semantics, apparently pen-and-paper, unchecked), so "does the same" at the UI level has no off-the-shelf definition
- biggest risk (inference): in Tauri/Electron apps, most memory is the webview/renderer, which Rust-side compression does not touch; peer-reviewed footprint data is nearly absent

## closest works

1. Chen et al., "Dargent: A silver bullet for verified data layout refinement", POPL 2023, https://www.trustworthy.systems/publications/papers/Chen_LOKMJR_23.pdf
   - [src] "The Dargent framework generates C code that manipulates data directly with the desired memory layout, while retaining the formal proof that this generated C code is correct with respect to the Cogent functional semantics."
   - A=P (layouts hand-written), V=Y, M=P; Cogent, not Rust
2. Bruno et al., "Compiler-Assisted Object Inlining with Value Fields", PLDI 2021, https://dl.acm.org/doi/10.1145/3453483.3454034
   - [unchecked] "improvements in throughput of up to 3x, memory footprint of up to 40%, and GC pause times of up to 35%"
   - A=P (developer marks value fields), V=N, M=Y; framework-heavy Java (Spark, Spring)
3. REM2.0, arXiv 2601.19207, https://arxiv.org/pdf/2601.19207
   - [arXiv] "connecting to CHARON and AENEAS to generate Coq equivalence proofs for a supported Rust subset"
   - A=Y, V=Y, M=N; refactorings, not layout changes
4. Lopes et al., "Alive2: bounded translation validation for LLVM", PLDI 2021, https://dl.acm.org/doi/pdf/10.1145/3453483.3454030
   - [unchecked] "fully automatic through the use of an SMT solver, and requires no changes to LLVM."
   - A=Y, V=P (bounded), M=N; no notion of changed data layout
5. Kim, Ryu, Hong, R2C2, arXiv 2611.18036
   - [arXiv] "validates C-to-Rust translation by proving in Rocq that the Rust program refines the C program"
   - A=P (AI-assisted proofs), V=Y, M=N; recipe could transfer
6. VERT, arXiv 2404.18852, https://arxiv.org/pdf/2404.18852
   - LLM proposes Rust, Kani proves equivalence to an oracle from rWasm (my paraphrase, unchecked)
   - A=Y, V=P (bounded), M=N; same propose-then-check loop
7. SWE-Opt, arXiv 2606.25530, https://arxiv.org/pdf/2606.25530
   - [arXiv] "SWE-Opt pairs each task with parameterized tests to evaluate runtime, peak memory, and Time-Weighted Memory Usage (TWMU)."
   - A=Y, V=N (tests only), M=Y

## 1. footprint of Electron/Tauri/Rust-frontend apps

- Malavolta et al., "Electron vs. Web", QUATIC 2024, http://www.ivanomalavolta.com/files/papers/QUATIC_2024_2.pdf
  - [src] "While Electron-based apps exhibit higher CPU utilization and in some cases slightly higher network usage, their Web-based counterparts tend to consume more energy and memory under various configurations."
  - only peer-reviewed Electron resource study found
- non-paper measurements (measure only)
  - [src] "An empty window took 59.5 MiB on Tauri and 86.0 MiB on Electron, counting every process." https://wolinski.com/blog/tauri-vs-electron-ipc-memory.html
  - [src] "Idle memory was much closer: Tauri used 142 MB, Electron 149 MB, and WPF 74 MB." https://dawloom.com/blog/tauri-vs-electron-vs-wpf-benchmark/
  - Tauri memory grows with real use: https://github.com/tauri-apps/tauri/issues/5889
  - WebKitGTK helper processes hold much memory; sum all processes
- Rust/Wasm frameworks
  - [src] GitHub comment, https://github.com/setjoin/setjoin/issues/618: "Dioxus (`1.27×` CPU, `1.66×` memory with 2× post-clear retention)"; baseline not named
  - [src] NR Tech Studio blog: "In internal tests simulating 10,000 concurrent state updates, Leptos maintained a 40% lower memory footprint compared to Yew."; method unpublished
- inference: Rust-side compression only reaches the app heap / Wasm linear memory, not the webview's fixed cost

## 2. automatic layout change and bloat (unverified)

- Dolby, Chien, "An Automatic Object Inlining Optimization and Its Evaluation", PLDI 2000, https://dl.acm.org/doi/10.1145/349299.349344
  - [unchecked] "optimizes class field layout to minimize code expansion."
  - A=Y, V=N, M=P
- Xu et al., "Finding Low-Utility Data Structures", PLDI 2010
  - [unchecked] "This disparity between the formation costs and accrued benefits of data structures is at the heart of much runtime bloat."
  - detection automatic, repair manual
  - related: Mitchell, Sevitsky OOPSLA 2007; Xu TOSEM 2015 http://web.cs.ucla.edu/~harryxu/papers/xu-tosem15.pdf
- rustc field reordering / niche optimization (rust-lang PR #70477, MCP #922)
  - [src] eddyb, PR #70477: "Perhaps, there's no formal proof of this and it's impossible to exhausively test, so we'd have to rely on convincing ourselves, …"
  - baseline any tool must beat; also unproven
- LLM memory optimizers: MARCO arXiv 2505.03906, [src] "On average, MARCO reduced peak memory consumption by 1.2%" (paper body, not abstract); EffiBench-X arXiv 2505.13004; no proofs

## 3. verified refinement and equivalence

- Godlin, Strichman, "Regression verification: proving the equivalence of similar programs", STVR 2013, https://ofers.dds.technion.ac.il/publications/stvr12.pdf
  - [src] "First, it mostly circumvents the problem of specifying what the program should do."
  - relies on similar structure; layout changes break it (inference)
- survey of Reve, SymDiff, RVT, ARDiff: arXiv 2207.14364
- LLM-Vectorizer, arXiv 2406.04693: LLM proposes, equivalence checker validates; speed, not memory
- Compiling by Proving, arXiv 2509.21793: optimizations from proofs, tested on Rust MIR; speed
- "A Refinement Methodology for Distributed Programs in Rust", https://dl.acm.org/doi/10.1145/3763119
  - [unchecked] "bottom-up refinement, which allows us to verify efficient Rust implementations including ones not initially written with verification in mind"
- "Verifying the Rust Standard Library", arXiv 2606.17374
  - [arXiv] "discuss the practical value of machine-checked proofs for a subset of undefined behaviors"

## 4. Rust verifiers, relevance to this idea

- Aeneas, Ho, Protzenko, ICFP 2022, arXiv 2206.07185
  - [arXiv] "We leverage Rust's rich region-based type system to eliminate memory reasoning for many Rust programs, as long as they do not rely on interior mutability or unsafe code."
  - inference: UI frameworks rely on interior mutability → main blocker
- RefinedRust, PLDI 2024, https://dl.acm.org/doi/10.1145/3656422
  - [unchecked] "a refinement type system—proven sound in the Coq proof assistant—with the goal of establishing foundational semi-automated functional correctness verification of both safe and unsafe Rust code."
  - layout-aware types; candidate for unsafe packed representations
- Gillian-Rust, arXiv 2403.15122
  - [arXiv] "split into powerful automated verification of safe Rust and targeted semi-automated verification of unsafe Rust."
- Verus, OOPSLA 2023: code re-typed inside `verus!`; manual proofs
- RustCompCert, arXiv 2602.07455: verified compiler for a Rust subset; no memory optimization

## 5. UI/reactive semantics

- no mechanized proof of virtual-DOM diff/patch correctness found; no verified Rust UI framework found
- "Reactive Semantics for UI Description Languages", arXiv 2508.13610
  - [arXiv] "This preliminary work may be used as a stepping stone to produce a formally verified compiler for UIDLs."
- React-tRace, arXiv 2507.05234: React Hooks semantics, not mechanized
- Willow, arXiv 2607.27074: type-and-effect system for render-based reactive programs

## Scholar pass

- method: 10 queries on scholar.google.com, top ~7 hits each; snippets [scholar] = verbatim Scholar excerpt (often elided/spliced)
- result: no hit is automatic + equivalence-proving + memory-reducing
- new relevant hits:
  - Pailoor, Wang, Dillig, "Semantic code refactoring for abstract data types", POPL 2024, https://dl.acm.org/doi/abs/10.1145/3632870 — A=Y V=Y M=N; closest automatic+verified data-structure change
    - [scholar] "… The original implementation of this ADT uses two data structures… and a relational specification relating the old and new data … of Our Refactoring Technique Assuming a sound Verify …"
  - Lammich, "Automatic data refinement", ITP 2013, https://link.springer.com/chapter/10.1007/978-3-642-39634-2_9 — Isabelle Refinement Framework (previously not covered); proof-producing, HOL not Rust
  - Greenaway, "Automated proof-producing abstraction of C code", PhD UNSW 2014 — opposite direction (abstracts C up)
    - [scholar] "… we automatically prove that the original low-level input is a refinement of our generated abstract specification …"
  - Britton, Potanin, Pak, "Verifying Extract Method Refactoring in Rust", OOPSLA 2025 companion, https://dl.acm.org/doi/pdf/10.1145/3758316 — A=Y V=Y M=N
    - [scholar] "… add an automated, zero-annotation equivalence check. Pipeline … Equivalence check (Coq): We automatically discharge …"
  - Madsen, Lhoták, Tip, "A Semantics for the Essence of React", ECOOP 2020, https://par.nsf.gov/biblio/10157540
    - [scholar] "… manipulate the DOM directly but instead operates on a "virtual DOM", by … semantics of React is required. This paper establishes such an understanding, in the form of a formal semantics …"
  - Brucker, Herzberg, "A formal semantics of the core DOM in Isabelle/HOL", WWW Companion 2018, https://dl.acm.org/doi/abs/10.1145/3184558.3185980 — mechanized real DOM, not virtual DOM
  - Tate, Stepp, Lerner, "Generating compiler optimizations from proofs", POPL 2010, https://dl.acm.org/doi/abs/10.1145/1707801.1706345
  - Lin, Yew, "A compiler framework for general memory layout optimizations targeting structures", INTERACT 2010, https://dl.acm.org/doi/abs/10.1145/1739025.1739033 — A=Y V=N M=Y
- correction: Dolby & Chien PLDI 2000 prove inlining equivalence on paper (not machine-checked)
  - [scholar] "… claim and prove the conditions under which it is … equivalent after object inlining is applied to a one-to-one field, and by Theorem 2, the …"
- RefinedRust does not model all Rust struct layout
  - [scholar] "… semantics that we do not yet account for, such as some details of Rust's layouting of structs …"
