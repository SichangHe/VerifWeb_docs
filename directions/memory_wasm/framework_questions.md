# Low-memory verified framework: open design questions
(authored by agents unless marked 🧑)

🧑 Human direction, Dec 1 (via vl_meeting_work): "Produce a formally verified framework that would use very little memory. And. The framework would drive the apps to use very little memory instead of. Us just saying that you can rewrite your app in some sort of agent setup". Joint framing approved: cannot-be-hacked + low-memory.

🧑 Requirements, human, Dec 1 (verbatim): "Exactly how we shrink memory usage does not really matter. What matters are that one. This would be something that would impact end users. Presumably, likely to be people who work do work in the browser. Two, it wouldn't affect their workflow or otherwise how the app functions. And three, we can use some mechanisms to show that it is. Guaranteed to be correct, in terms of the corners we cut the metal."
- 🤖 i.e. (1) helps end users, likely people who work in the browser; (2) app behavior and workflow unchanged; (3) the memory savings are proved correct

🧑 Scope, human, Dec 1 (verbatim): "The framework should dictate that pretty much anything the app uses would be small,"
- 🤖 i.e. the framework keeps everything the app uses small, not only the framework's own runtime

0. What is the concrete problem? Placement (browser, edge, device) follows from it.
    - 🧑 human, Dec 1 (verbatim): "It doesn't quite matter where the thing should run. In terms of choosing a direction. what it should, where it should run, should depend on what the problem is."
    - whose memory: end-user devices, servers, or both?
    - which apps: data-heavy (spreadsheets, maps, editors) or every web app?
    - what pain: tabs reloaded or killed, cost of buying RAM, devices that can't run the app?
1. Base: fork an existing Rust UI framework (Dioxus or Leptos), or build a new one?
    - fork: real apps from day one
    - new: verification is easier
2. (dropped: the human said the shrinking mechanism does not matter; see requirements)
3. What exactly is proved?
    - runtime is memory-safe and cannot be made to run attacker code (cannot-be-hacked)
    - a stated memory bound per app
    - any automatic shrinking preserves app behavior
    - per the human's rule, proofs cover the real Rust code, not only a model
4. Evaluation: port 2-3 real data-heavy apps (IronCalc spreadsheet, a map viewer, an editor) and compare memory with the originals?

After these are settled: prior-work check (what is new versus existing verified or low-memory UI frameworks), then a design worker.
