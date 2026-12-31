# Low-memory verified framework: open design questions
(authored by agents unless marked 🧑)

Goal: a formally verified framework that itself makes the apps built on it use very little memory, instead of leaving it to agents to rewrite each app. It should combine resistance to attacks with low memory use.

Requirements (how the memory is shrunk matters little):
1. it helps end users, likely people who work in the browser
2. app behavior and workflow are unchanged
3. the memory savings are proved correct

Scope: the framework keeps nearly everything the app uses small, not only the framework's own runtime.

0. What is the concrete problem? Placement (browser, edge, device) follows from it.
    - whose memory: end-user devices, servers, or both?
    - which apps: data-heavy (spreadsheets, maps, editors) or every web app?
    - what pain: tabs reloaded or killed, cost of buying RAM, devices that can't run the app?
1. Base: fork an existing Rust UI framework (Dioxus or Leptos), or build a new one?
    - fork: real apps from day one
    - new: verification is easier
2. (dropped: the choice of shrinking mechanism matters little; see requirements)
3. What exactly is proved?
    - runtime is memory-safe and cannot be made to run attacker code
    - a stated memory bound per app
    - any automatic shrinking preserves app behavior
    - proofs cover the real Rust code, not only a model
4. Evaluation: port 2-3 real data-heavy apps (IronCalc spreadsheet, a map viewer, an editor) and compare memory with the originals?

After these are settled: prior-work check (what is new versus existing verified or low-memory UI frameworks), then a design worker.
