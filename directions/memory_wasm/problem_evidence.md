# Question 0 evidence: memory pressure from many tabs
(authored by agents unless marked 🧑)

🧑 Human, Dec 1 (verbatim): "It doesn't quite matter where the thing should run. In terms of choosing a direction. what it should, where it should run, should depend on what the problem is."
🧑 Human, Dec 1 (verbatim): "I don't get this problem. I think the Figma case is extreme. Usually, people don't run out of. Memory with a single tab, but with several, and that's notably a Chrome issue."

Labels: fact = a cited source says it; inference / opinion = mine; "?" = not found.
Retrieved 2026-12-01 by subagents through a fetch tool that may trim quotes; re-check wording at the URL before citing in a paper. "(snippet)" = seen only in a search-engine summary, not fetched.

## Takeaways

1. Browsers hit memory pressure from many tabs at very large scale (fact). Edge put tabs to sleep 1.38 billion times in one month (September 2022) because device memory was near its limit. That is one browser, on Windows only.
2. Chrome's answer is to discard background tabs and reload them on return (fact). Google claims Memory Saver uses "up to 40% and 10GB less memory". ? Google publishes no discard counts, although Chromium records them in its internal metrics.
3. Most people keep few tabs, but a heavy tail keeps many (fact, small 2010 study). The median was 1–6 tabs for 20 of 21 users, and the maximum was 42 tabs at once.
   - ? no recent, large, verified distribution of tab counts, and none specific to work
   - a CHI 2021 survey reportedly found 25% had a crash from too many tabs (snippet; full text not fetched)
4. ? no credible independent measurement of per-tab memory. Edge reports about 1.7 GB average browser memory across about 40,000 devices.
5. Opinion: the problem worth targeting is the sum of many moderate tabs exceeding device RAM. The pain is discards, reloads that lose state, and slowdowns, not one tab hitting a cap. Shrinking each app's memory raises how many tabs fit before discards begin.
   - weakest link: no published frequency numbers for Chrome itself

## 1. How often browsers discard or sleep tabs under memory pressure

- Microsoft Edge blog, 2022-12-06, https://blogs.windows.com/msedgedev/2022/12/06/sleeping-tabs-edge-105-sleep-before-discarding/:
  - "Starting in Microsoft Edge 105, we automatically sleep high resource tabs when your device's memory is near its limit."
  - "In September 2022, we slept 1.38 billion tabs to relieve memory pressure on Windows devices as a part of this update."
  - "Sleeping a tab saves 83% of its memory on average" (sentence trimmed by the fetch tool)
- Microsoft Edge blog, 2020-12-09, https://blogs.windows.com/msedgedev/2020/12/09/sleeping-tabs-beta-performance/: "Using sleeping tabs on Microsoft Edge typically reduces memory usage by 32% on average." Its chart compares 1675.29 MB average browser memory with normal background tabs against 1146.12 MB with sleeping tabs, "aggregated across ~40,000 devices".
- Google Chrome blog, Mark Chang, 2022-12-08, https://blog.google/products/chrome/new-chrome-features-to-save-battery-and-make-browsing-smoother/:
  - "we're introducing two new performance settings so Chrome uses up to 40% and 10GB less memory to keep your tabs running smoothly"
  - "Have a bunch of tabs open in Chrome that you plan to come back to later? Memory Saver mode frees up memory from tabs you aren't currently using so the active websites you're browsing have the smoothest possible experience."
  - "Any inactive tabs will be reloaded when you need them."
- Google Chrome Help, https://support.google.com/chrome/answer/12929150: "To save your computer's memory and help active tabs run smoothly, Chrome deactivates tabs that you aren't currently using. When you access an inactive tab, it automatically reloads."
- Chromium, "Tab Discarding and Reloading" (Chrome OS, undated), https://www.chromium.org/chromium-os/chromiumos-design-docs/tab-discarding-and-reloading/:
  - "Why are my tabs reloading? Your device is out of memory. Like your Android phone or tablet, Chrome is silently closing background tabs in order to make memory available. When you click on one of those tabs it reloads."
  - "How often are users affected by this? The majority of Chrome OS users have only one or two tabs open. Even users with more tabs open rarely run out of memory. ... We have internal UMA metrics on all these conditions."
- Chromium, "Chrome OS Out of Memory Design", https://www.chromium.org/chromium-os/chromiumos-design-docs/out-of-memory-handling/: "If it is running background tabs, those tabs are reloaded when the user switches to them."
- Chromium source `tab_manager.cc` (snippet): records the internal metric `Tabs.Discard.DiscardInLastMinute`; values not published

## 2. How many tabs people keep open

- Dubroy and Balakrishnan, CHI 2010, 21 Firefox users logged 13–21 days each, https://dubroy.com/research/chi2010-a-study-of-tabbed-browsing.pdf:
  - "The most common number of tabs to have open is one, with a steady descent down to 9. There is a second peak at 16 tabs, but this was almost entirely due to just two of the participants, P14 and P20."
  - "Participant 14 had by far the highest median number of tabs open with 17, while no other participant had a median higher than 6. Participant 20 had the highest number of tabs open at once, with 42."
  - "17 participants reported that they often use tabs as a reminder to do something."
- Chang, Kittur et al., "When the Tab Comes Due", CHI 2021, DOI 10.1145/3411764.3445585 (snippet; full text not fetched): 25% of a preliminary survey of 64 people said their browser or computer had crashed from too many tabs. 37.3% of 633 tabs studied were "reminder tabs".
- Firefox Test Pilot, 2010, about 27,000 users (snippet): "About one-half of users kept an average of more than 2.38 tabs open, and one-quarter kept an average of at least 3.59 tabs open"
- ? no Chrome, Edge, or Mozilla percentiles published; no study of work tabs specifically. Two 2026 figures (medians of 11.5 and 17) appeared in searches but were not verified.

## 3. Memory per tab

- ? no credible independent measurement found; only blogs selling tab-suspension extensions (snippet)
- inference: our own measurements fill part of this gap: 20–25 MB renderer memory for an empty TodoMVC, 109–138 MB for Excalidraw or MapLibre with no data loaded (measure.md, measure_data.md)

## 4. Context: device RAM and price

- DeviceAtlas (about 2019), https://deviceatlas.com/blog/most-common-smartphone-ram-by-country: India "1GB 29.20% 2. 2GB 22.94%"; ? no current installed-base share
- DRAM prices and shrinking RAM in budget devices: [prices.md](prices.md)

## Gaps

- Chrome's own discard and memory-pressure frequency (kept internally, not published)
- recent, large tab-count distribution, especially for work
- whether discards actually lose users' state or time: no measured study found
