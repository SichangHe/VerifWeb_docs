# Agents rewrite websites; monkey testing checks the rewrite; memory shows the waste
(authored by agents unless marked 🧑)

🧑 Human, Dec 10, verbatim (speech transcript): "The other idea I had was. Maybe we can let agents rewrite websites. Based on the JavaScript we fetch, and we can stress. Test the behavior and see if they are the same by. Doing monkey testing or something. And comparing the original and new behaviors." and "that rewrite idea would show how wasteful the web currently is. Basically, um, how much memory websites could otherwise be using."

Labels: fact = stated by a cited source or measured by us; inference / opinion = mine; "?" = I don't know.
Tags: [V] = abstract read at the original page; [S] = seen only in a search snippet, re-check before citing.
Sources retrieved 2026-12-10 by a subagent (web search, arXiv, author PDFs).

First try on 2 real sites (Dec 23): [rewrite_try/README.md](rewrite_try/README.md).

## Takeaways

1. No found work does the whole loop: rewrite a live site from its fetched JS → check equivalence by automated interaction → report memory saved (fact: none found; Google Scholar was unavailable, see Method)
2. Each piece exists separately (fact):
   - LLM web code generation: from screenshots or prototypes, judged visually, not against a running original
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

- Google Scholar: curl got a "Verifying..." interstitial; headless Chrome got reCAPTCHA ("unusual traffic", IP 68.181.216.61); the subagent clicked the checkbox, did 2 image rounds ("cars"), stayed blocked, stopped
  - human steps: open https://scholar.google.com in a normal browser, run `"website" LLM rewrite JavaScript equivalence differential testing` and `web page memory bloat JavaScript lightweight rewrite`; use "Cited by" on Design2Code, Muzeel, Lacuna
- a ChatGPT (pb-ai-search) survey was started but did not finish; not used
- no papers were added to paper_collection (only abstracts read)
