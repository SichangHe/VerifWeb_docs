# Agents rewrite websites; monkey testing checks the rewrite; memory shows the waste
(authored by agents unless marked 🧑)

🧑 Human, Dec 10, verbatim (speech transcript): "The other idea I had was. Maybe we can let agents rewrite websites. Based on the JavaScript we fetch, and we can stress. Test the behavior and see if they are the same by. Doing monkey testing or something. And comparing the original and new behaviors." and "that rewrite idea would show how wasteful the web currently is. Basically, um, how much memory websites could otherwise be using."

Labels: fact = stated by a cited source or measured by us; inference / opinion = mine; "?" = I don't know.
Tags: [V] = abstract read at the original page; [S] = seen only in a search snippet, re-check before citing.
Sources retrieved 2026-12-10 by a subagent (web search, arXiv, author PDFs).

First try on 5 real sites (Dec 23 and 24): [rewrite_try/README.md](rewrite_try/README.md).

## Takeaways

1. No found work does the whole loop: rewrite a live site from its fetched JS → check equivalence by automated interaction → report memory saved (fact: none found, including in a Google Scholar pass on Dec 23, first result page per query only; see Scholar pass)
   - closest: RecreationWorld has agents re-implement a running reference app and tests behavior against it, but bars them from its code and does not measure memory
2. Each piece exists separately (fact):
   - LLM web code generation: from screenshots or prototypes, judged visually, not against a running original (exception found Dec 23: RecreationWorld, see Scholar pass)
   - differential testing of LLM translations: for libraries/CLIs (C→Rust, TS→Rust), not for web UIs
   - web bloat: measures unused JS (~70% of functions unused per Muzeel [S]) or proposes lighter variants, but not "the same app, rewritten lean"
3. What would be new (inference):
   - an upper bound on web waste stated as "a functionally equivalent (under testing) version uses X× less memory", per real site
   - an equivalence oracle for web apps: original vs rewrite, under the same recorded network and replayed/monkey inputs, compared by DOM/screen/network trace
4. Main risk (inference): reviewers ask "did you drop features?"; testing only gives coverage numbers, not proof
   - same concern the human raised for the Rust rewrite idea (js_to_rust.md)
   - mitigations: report coverage of the original's JS (functions/branches hit), plus a list of what the rewrite omits by design
5. Where savings could come from (inference from measure.md, measure_data.md): DOM size, framework state, unused JS, data over-representation (45× in MapLibre, IronCalc); a rewrite can attack all of these at once, unlike any single prior optimization

## Prior work

### 1. LLM rewriting / generating web apps
- Design2Code, Si et al., arXiv 2403.03163, 2024 [V], https://arxiv.org/abs/2403.03163
  - "In this work, we construct Design2Code - the first real-world benchmark for this task."
  - input is a screenshot; judged by visual similarity; static pages only
- Interaction2Code, Xiao et al., arXiv 2411.03292, 2024 [V], https://arxiv.org/abs/2411.03292
  - "existing benchmarks only contain static web pages for evaluation and ignore the dynamic interaction"
  - adds interactions, but from prototypes, not real sites' JS
- WebGen-Bench, Lu et al., arXiv 2505.03733, 2025 [V], https://arxiv.org/abs/2505.03733
  - "measure an LLM-based agent's ability to create multi-file website codebases from scratch"
  - from scratch, checked by an agent running test cases; no original to compare against
- difference from us (inference): none starts from a real site's code, none compares behavior to an original, none measures memory

### 2. Differential testing of translations
- Pan et al., "Lost in Translation", arXiv 2308.03109 (ICSE 2024, from memory) [V], https://arxiv.org/abs/2308.03109
  - studies bugs LLMs introduce when translating code
- Eniser et al., "Towards Translating Real-World Code with LLMs: A Study of Translating to Rust", arXiv 2405.11514, 2024 [V], https://arxiv.org/abs/2405.11514
  - "LLM's effectiveness on translating real-world code remains largely unstudied."
  - checks equivalence with a cross-language differential fuzzer; closest method to ours, but no UI
- RustAssure, arXiv 2510.07604, 2025 [S]: differential symbolic testing of LLM C→Rust
- practitioner ports checked by differential tests [S, not papers]: Prime Intellect TS→Rust agent port; vjeux's 100k-line TS→Rust port compared over ~2M random battles

### 3. Exploring and replaying web UIs
- Crawljax, Mesbah, van Deursen, Lenselink, ACM TWEB 2012 [V], https://people.ece.ubc.ca/amesbah/resources/papers/tweb-final-old.pdf
  - "This inferred model can be used, for instance, in program comprehension, analysis and testing of dynamic web states, or for generating a static version of the application."
  - gives a state graph usable as the comparison target
- Mugshot, Mickens, Elson, Howell, NSDI 2010 [V], https://www.microsoft.com/en-us/research/wp-content/uploads/2010/04/mugshot.pdf
  - "Mugshot's goal is to provide low-overhead, 'always-on' capture and replay for web-deployed JavaScript programs."
  - removes nondeterminism (time, random, network) so two runs are comparable
- X-PERT, Choudhary, Versee, Orso, ICSE 2013 [S]: compares the same app across browsers; same oracle shape as ours (two renderings, one expected behavior)
- X-Check [S], https://www.researchgate.net/publication/307573414: combines record/replay and Crawljax for cross-browser checks
- known tools, from memory (unverified): Gremlins.js (monkey testing), Mahimahi (network record/replay, ATC 2015)

### 4. Web bloat and memory
- Muzeel, Kupoluyi et al., arXiv 2106.08948 (IMC 2022 per search) [V], https://arxiv.org/abs/2106.08948
  - "additional functions that are not used by the page but unnecessarily downloaded and processed by the browser"
- Lacuna, Malavolta et al., IEEE TSE 2023, arXiv 2308.16729 [V], https://arxiv.org/abs/2308.16729
  - "the adoption of such libraries results in the introduction of JavaScript dead code, i.e., code implementing unused functionalities."
- WebMedic, Naseer, Benson, Netravali, HotMobile 2021 [V], https://cs.brown.edu/people/tab/papers/WebMedic_HotMobile21.pdf
  - "We discover that the primary culprit for hitting memory constraints is JavaScript execution which existing optimizations are ill-suited to alleviate."
  - closest motivation; it trades functionality for memory, we would try to keep it
- SpeedReader, Ghasemisharif et al., arXiv 1811.03661 [V]: reader mode; drops page elements, not equivalent
- "Stop Trying to Make Fetch Happen: Towards a Modality-Aware ..." ACM 2026 [S], https://dl.acm.org/doi/pdf/10.1145/3777912.3839788
  - per snippet: 17–98% fewer bytes, 39–76% less CPU, 11–53% less memory; authors/venue not captured (ACM 403)

## Scholar pass (Dec 23)

14 Scholar pages, first result page each. Queries, in order:

1. `LLM rewrite website JavaScript equivalence differential testing` (mostly noise)
2. `web page memory usage JavaScript bloat reduction`
3. `automatically migrating web application framework behavior preserving LLM`
4. `record replay web application regression testing equivalence DOM comparison LLM migration`
5. `JavaScript framework memory overhead measurement React`
6. `LLM code translation web application user interface equivalence GUI testing`
7. `"web bloat" memory low-end devices`
8. cited-by of Muzeel (page 1 of 4)
9. WebMedic title search, then 10. its cited-by (page 1 of 3)
11. `program synthesis of websites from an existing running web application` (noise)
12. `LLM agent rewrite webpage JavaScript lightweight preserving functionality`
13. `coding agents clone live website behavioral equivalence benchmark reimplement web app`
14. `LLM agent reimplement existing web application from minified JavaScript verify by GUI exploration`

Does anything do the whole loop? None found (fact, within these pages; Design2Code and Lacuna cited-by were not searched).

New works ("differs" lines are my reading of the abstract or snippet):

- Bai et al., "RecreationWorld: Scalable and Verifiable Environments for Hybrid Computer-Use Agents", arXiv 2609.22000, 2026, https://arxiv.org/abs/2609.22000
  - [V] "given a running reference, an agent must discover its behavior and build a faithful implementation with no prescribed workflow."
  - differs (full text checked): agents see only the running app and are kept from its source, "Without isolation, an agent could read reference source code or build artifacts" [V]; ours starts from the served code. The word "memory" does not occur in the paper. Its tests are written and reviewed per app; ours are random action replays.
  - it is a benchmark and training environment on open-source apps. Its result is a warning for us: "passes all programmatic tests on just 2.8% of tasks" [V]
- Pandey et al., "MAML: Towards a Faster Web in Developing Regions", WWW 2025, arXiv 2502.15708, https://arxiv.org/abs/2502.15708
  - [V] "We benchmark MAML in terms of page load times and sizes, using a translator which can automatically port any webpage to MAML."
  - differs: ports pages to a new lean language; abstract reports speed and size, not memory or automated behavior testing
- Busch, Bainczyk, Steffen, "Towards LLM-Based System Migration in Language-Driven Engineering", 2024 (Engineering of Computer-Based Systems), https://link.springer.com/chapter/10.1007/978-3-031-49252-5_14
  - [V] "this allows to easily test the correctness of migration by learning the difference automaton for the generated products of the source and the target system of the migration."
  - differs: JS to TS migration of their own game generator; the difference automaton is a candidate oracle for us
- Liu, Yang, Zhang, Xie, "Understanding Automated Web GUI Testing: An Empirical Study Across Exploration Strategies and State Abstractions", arXiv 2606.16650, 2026, https://arxiv.org/abs/2606.16650
  - [V] "We also find that code coverage is weakly correlated with failure-revealing ability"
  - differs: tests one app, no original vs rewrite; so coverage alone is a weak answer to "did you drop features?"
- Naseer, Benson, "JS Capsules: A Framework for Capturing Fine-grained JavaScript Memory Measurements for the Mobile Web", Proc. ACM Meas. Anal. Comput. Syst., 2023, https://doi.org/10.1145/3579327
  - [V] (publisher's abstract as deposited in Crossref) "our measurements show that the memory implications of JavaScript extends far beyond V8"
  - differs: measurement only; supports measuring renderer memory, not just JS heap
- Ghosh, Pal (as shown), "Source-Grounded Executable Evaluation of Software-Migration Agents", OpenReview, https://openreview.net/forum?id=1CdTx1fkTw
  - [S] "deterministic DOM postcondition, missed by the static and LLM-…"
  - differs: evaluates migration agents; full abstract not read (browser check)
- O'Hagan, Wilson, McGill, "WebPerceptor: An Open Source Chromium Plugin for Real-Time LLM-Based In-Line, In-Browser Re-Writing of Website Content", CHI EA 2026, https://dl.acm.org/doi/abs/10.1145/3772363.3798730
  - [S] "LLM (ie an Ollama served model with a lightweight Node.js …"
  - differs: by title, rewrites page content in the browser, not the app's code
- Saarinen et al., "Understanding and mitigating webpage data bloat: Causes and preventive measures", ACM SIGENERGY (as shown, truncated), 2024, https://dl.acm.org/doi/abs/10.1145/3727200.3727216
  - [S] "These include removing unused CSS and JavaScript…"
  - differs: bytes transferred and preventive advice, no rewrite
- Pati, Zaki, "Evaluating the efficacy of Next. js: A comparative analysis with React. js on performance, SEO, and global network equity", WWW Companion 2025, https://dl.acm.org/doi/abs/10.1145/3701716.3715565
  - [S] "This paper investigates the efficacy of Next. js as a framework addressing the challenges posed by React. js"
  - differs: framework comparison, not a behavior-checked rewrite
- Greiner et al., "LLM-Based Legacy Application Re-engineering Platform: An Experience Report of Migrating a Web Application", Proc. 2nd workshop (AI for Software Modernization), 2026, https://dl.acm.org/doi/abs/10.1145/3843775.3844548
  - [S] "migrate front-ends to a novel technology stack automatically."
  - differs: modernization from source, no memory goal seen in the snippet

Update on an entry in section 4: "Stop Trying to Make Fetch Happen" is by Habib, Balachandran, Demir, Durumeric, IMC 2026 (Crossref).

## Proposed pilot (no CPU-heavy work; a few browser runs)

1. sites (opinion): 3 tiers, all with public code or offline-capable, so the server is not a confound
   - small: TodoMVC React (already measured, measure.md)
   - medium: x-spreadsheet or Excalidraw (already measured, measure_data.md)
   - real-world: one content site captured offline (e.g. a news article page) via a recorded HAR
2. rewrite: an agent gets the fetched bundle + recorded network + screenshots, writes a lean version
   - two variants: same stack (vanilla JS, no framework) and Rust/Wasm; separates "framework waste" from "language"
3. behavior check:
   - replay network from the recording (Mahimahi-style); freeze time/random (Mugshot-style)
   - drive both apps with the same seeded monkey input sequence (Gremlins-style) plus a Crawljax-style state crawl
   - compare after each step: normalized DOM text/structure, screenshot diff, outgoing requests, localStorage
   - report coverage of original JS functions hit, and every mismatch classified (bug vs intended omission)
4. memory: renderer PSS + JS heap + Blink GC per state, as in measure.md, at small and large data sizes
5. success signal: rewrite passes the check with ≥X% coverage and uses notably less memory; X to be decided by the human

## Open questions for the human

- is the target claim an upper bound on waste ("could use"), or a tool that produces deployable lean sites?
- is testing-based equivalence acceptable, or must this connect to the verified-optimization line (js_to_rust.md)?
- should the rewrite keep the original's server API exactly (so it is a drop-in), or may it change it?

## Method

- Google Scholar, Dec 10: blocked (curl interstitial; headless Chrome reCAPTCHA, 2 image rounds, still blocked)
- Google Scholar, Dec 23: worked in the PB browser; one reCAPTCHA on the first query
  - attempt 1 `pb-captcha-solve` (audio) crashed: `cpu-run` not found on this machine
  - attempt 2 image challenge solved by the agent; no CAPTCHA in the 13 later searches
  - not done: cited-by of Design2Code and Lacuna
- a ChatGPT (pb-ai-search) survey was started but did not finish; not used
- no papers were added to paper_collection (only abstracts read)
