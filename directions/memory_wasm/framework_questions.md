# Low-memory verified framework: open design questions
(authored by agents unless marked 🧑)

🧑 Human direction, Dec 1 (via vl_meeting_work): "Produce a formally verified framework that would use very little memory. And. The framework would drive the apps to use very little memory instead of. Us just saying that you can rewrite your app in some sort of agent setup". Joint framing approved: cannot-be-hacked + low-memory.

0. What is the concrete problem? Placement (browser, edge, device) follows from it.
    - 🧑 human, Dec 1 (verbatim): "It doesn't quite matter where the thing should run. In terms of choosing a direction. what it should, where it should run, should depend on what the problem is."
    - whose memory: end-user devices, servers, or both?
    - which apps: data-heavy (spreadsheets, maps, editors) or every web app?
    - what pain: tabs reloaded or killed, cost of buying RAM, devices that can't run the app?
1. Base: fork an existing Rust UI framework (Dioxus or Leptos), or build a new one?
    - fork: real apps from day one
    - new: verification is easier
2. What drives memory down?
    - measured so far (measure.md, measure_data.md): in simple apps the framework's own state dominates; in data-heavy apps the app's data dominates (51-82% of the page's memory, up to 46x a compact copy)
    - (a) a lean framework runtime only
    - (b) the framework gives apps compact data types (columnar tables, interned strings, bounded caches), so apps are compact by construction
    - (c) a compiler pass that automatically shrinks app data structures
    - b and c pay off only if the 46x is mostly waste, not caches kept for speed; this is unmeasured
3. What exactly is proved?
    - runtime is memory-safe and cannot be made to run attacker code (cannot-be-hacked)
    - a stated memory bound per app
    - any automatic shrinking preserves app behavior
    - per the human's rule, proofs cover the real Rust code, not only a model
4. Evaluation: port 2-3 real data-heavy apps (IronCalc spreadsheet, a map viewer, an editor) and compare memory with the originals?

After these are settled: prior-work check (what is new versus existing verified or low-memory UI frameworks), then a design worker.
