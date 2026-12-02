# Servo as an agent browser: first trial
(authored by agents unless marked 🧑)

🧑 "see if. We can make Servo work as an agent browser."

Labels: [F] measured here, [I] inference, [O] opinion. Raw data, scripts: private repo SichangHe/servo_private (`suite/`, `mem/`). Fork: SichangHe/servo--servo (untouched).

## Takeaways
- [F] yes, it works today with no build: Servo nightly 2026-12-01 (0.9.0-0ad37176b) `servoshell -z --webdriver=PORT` gives headless + W3C WebDriver
- [F] success rate: 20 real-site tasks, 2 runs each, Servo 19/20, headless Chrome 157 19/20, same sets both runs
  - Servo fail: Wikipedia search box laid out 0x0, so typing gives `element not interactable` (layout bug)
  - Chrome fail: DuckDuckGo bot challenge; Servo got real results
- [F] memory is not Servo's advantage yet (total PSS, single runs, noisy)
  - 1 tab: Servo 85MB, Chrome 274MB, Lightpanda 23MB
  - 25 tabs: Servo 1712MB, Servo `--multiprocess` 2715MB, Chrome 1331MB, Lightpanda 331MB with only 16/25 loaded
  - marginal per tab: Servo ~68MB, multiprocess ~109MB, Chrome ~44MB, Lightpanda ~21MB
- [I] Servo is a viable agent-browser engine for compat; per-tab memory is the gap to close, which fits the VerifWeb angle of bounding memory per tab in Rust

## WebDriver coverage in Servo
- [F] works: navigate, back/forward/refresh, find (css, xpath, link text), click, send keys, clear, execute sync/async, page+element screenshot, cookies, new/switch/close tab, actions, frames
- [F] not implemented (HTTP 500 "Command not implemented"): fullscreen, element displayed, computed label/role, print
- [F] quirks: requests need `Content-Type: application/json`; `window/new` type window returns a tab; unknown endpoint 405 not 404
- [F] `--multiprocess` works headless but leaves orphan `--content-process` processes

## Caveats
- one run per memory cell; Servo idle baseline varied 57-103MB
- Servo tabs were loaded sequentially, Chrome/Lightpanda concurrently
- Lightpanda: one CDP connection per tab, 503 after ~16; no rendering, not like-for-like
- tasks are scripted WebDriver steps, not an LLM agent

## Open questions
- why does Servo's 2nd-5th tab cost so much (85MB at 1 tab, 627MB at 5)? shared caches vs per-webview layout/JS heap
- where could Rust code bound per-webview memory or prove webview isolation (single-process mode shares one address space)
