# Question 0 evidence: whose memory hurts, in which apps, and how
(authored by agents unless marked 🧑)

🧑 Human, Dec 1 (verbatim): "It doesn't quite matter where the thing should run. In terms of choosing a direction. what it should, where it should run, should depend on what the problem is."

Labels: fact = a cited source says it; inference / opinion = mine; "?" = not found.
Retrieved 2026-12-01 by subagents through a fetch tool that may trim quotes; re-check wording at the URL before citing in a paper. "(snippet)" = seen only in a search-engine summary, not fetched.
Related: memory prices in [prices.md](prices.md); our measurements in [measure.md](measure.md) and [measure_data.md](measure_data.md).

## Takeaways

1. The clearest documented pain is data-heavy apps hitting a hard per-tab memory cap. Figma locks files at 2 GB per tab (fact). Our own measurement found IronCalc data at 46× its compact size (fact, measure_data.md).
   - inference: this pain is the same on every device, so it does not depend on owning a cheap phone
2. On end-user devices, the pain is that browsers silently discard tabs and reload them (fact). How often this happens is not published: Google says it has internal metrics but gives no numbers.
3. Low-RAM devices were common, but the newest data we have is from about 2019. Back then 1 GB was the most common RAM in India, at 29%. ? We found no current installed-base share.
   - the DRAM shortage is pushing budget phones back to less RAM (prices.md)
4. On servers, memory is a top cost and limits how many tenants fit on a machine (fact: Cloudflare, Meta, Azure). Cloudflare Workers caps each isolate at 128 MB, and AWS Lambda bills by memory × time.
   - ? we found no source linking web-app memory to server cost; this server evidence is about memory in general
5. Opinion: the best-supported problem statement is "data-heavy browser apps hit memory caps and get killed", with server density as a second use. Weakest link: no frequency numbers for tab kills.

## 1. Apps hitting memory caps (data-heavy)

- Figma Help Center, "Reduce memory usage in files", https://help.figma.com/hc/en-us/articles/360040528173-Reduce-memory-usage-in-files (undated):
  - "Figma uses WASM memory to render layers and objects on the canvas and deliver a collaborative multiplayer experience."
  - "there's an active memory limit of 2GB per browser tab"
  - "these limitations apply even when you're using Figma's desktop applications."
  - "If your file reaches `100%` of your memory limit, Figma will lock the file and inform you that there's no available memory."
- Andrew Chan (Figma engineer), "Notes From Figma II", https://andrewkchan.dev/posts/figma2.html ("As of July 2024"); fragments as returned by the fetch tool:
  - "WebAssembly still only supports 32-bit addressing, meaning 4GB is the most memory you'll ever be able to work with"
  - "This meant we would actually run into out-of-memory issues on desktop"
  - "UX issues like the app being killed when backgrounded on mobile when the workload wasn't actually all that high."
- Figma PM Jacob Miller, quoted in RedMonk "Wasm's Identity Crisis", 2025-10-17, https://redmonk.com/kholterhoff/2025/10/17/wasms-identity-crisis/ (snippet): "We see a bunch of restrictions due to the 32 bit cap today here at Figma."
- Google Workspace Updates, 2022-03, https://workspaceupdates.googleblog.com/2022/03/ten-million-cells-google-sheets.html: "We've increased the cell limit in Google Sheets from up to five million cells to up to ten million cells."
  - the page does not say the limit is due to memory
- ? we found no official memory statements for Excel for the web, Notion, Slack, or VS Code for the web

## 2. End-user devices: tab discards and kills

- Chromium, "Tab Discarding and Reloading" (Chrome OS, undated), https://www.chromium.org/chromium-os/chromiumos-design-docs/tab-discarding-and-reloading/:
  - "Why are my tabs reloading? Your device is out of memory. Like your Android phone or tablet, Chrome is silently closing background tabs in order to make memory available. When you click on one of those tabs it reloads."
  - "How often are users affected by this? The majority of Chrome OS users have only one or two tabs open. Even users with more tabs open rarely run out of memory. ... We have internal UMA metrics on all these conditions."
- Chromium, "Chrome OS Out of Memory Design", https://www.chromium.org/chromium-os/chromiumos-design-docs/out-of-memory-handling/: "If that renderer is running the frontmost tab, the user sees a "He's dead, Jim" page informing the user that the tab was killed. If it is running background tabs, those tabs are reloaded when the user switches to them."
- Google Chrome Help, https://support.google.com/chrome/answer/12929150: "To save your computer's memory and help active tabs run smoothly, Chrome deactivates tabs that you aren't currently using. When you access an inactive tab, it automatically reloads."
- Google blog, October 2024, https://blog.google/products-and-platforms/products/chrome/google-chrome-performance-controls-october-2024/: "Memory Saver, which speeds up your browser by freeing up memory from inactive tabs, now offers Moderate, Balanced and Maximum modes."
- Chromium issue 477628 title (snippet): "foreground renderer process is killed by low memory killer"
- iOS Safari: third-party reports only (snippet) that iOS kills the page's process and Safari shows "A problem repeatedly occurred"; ? no Apple primary source
- ? no public numbers on how often tabs are discarded, reloaded, or crash out of memory
- Facebook iOS app (native, not web), Engineering at Meta, 2015-08-24, https://engineering.fb.com/2015/08/24/ios/reducing-fooms-in-the-facebook-ios-app/: "we saw a significant decrease in (F)OOMs and in the number of user reports of the app crashing." The post uses "OOM" for out-of-memory and "FOOM" for an OOM while the app is in the foreground.
  - inference: users notice and report memory kills as crashes

## 3. How common low-RAM devices are

- DeviceAtlas, "Most common smartphone RAM by country" (about 2019), https://deviceatlas.com/blog/most-common-smartphone-ram-by-country; top RAM sizes and shares, verbatim from the page:
  - India: "1GB 29.20% 2. 2GB 22.94% 3. 3GB 15.17% 4. 4GB 9.79% 5. 0.5GB 8.56%"
  - Germany: "2GB 23.30% 2. 1GB 22.90% 3. 3GB 16.38% 4. 4GB 13.91% 5. 0.5GB 4.73%"
- Android Go (snippet): over 250 million monthly active devices (TechCrunch, 2022); Google requires it on new devices with ≤2 GB RAM
- ? no current installed-base distribution found (Chrome UX Report device-memory data via BigQuery is a possible source, not queried)

## 4. Servers

- Cloudflare blog, "Cloud Computing without Containers", 2018-11-09, https://blog.cloudflare.com/cloud-computing-without-containers/:
  - "Memory is often the highest cost of running a customer's code (even higher than the CPU)"
  - "A basic Node Lambda running no real code consumes 35 MB of memory." / "When you can share the runtime between all of the Isolates as we do, that drops to around 3 MB."
- Cloudflare Workers limits, https://developers.cloudflare.com/workers/platform/limits/: "Each isolate can consume up to 128 MB of memory, including the JavaScript heap and WebAssembly allocations."
- AWS Lambda pricing, https://aws.amazon.com/lambda/pricing/: "Duration cost depends on the amount of memory you allocate to your function." Worked example: "$0.0000166667 per GB-s"
- Weiner and Schatzberg, Engineering at Meta, 2022-06-20, https://engineering.fb.com/2022/06/20/data-infrastructure/transparent-memory-offloading-more-memory-at-a-fraction-of-the-cost-and-power/: "We expect the cost of DRAM to grow, reaching 33 percent of our infrastructure spend."
- Li, Berger et al., "Pond", ASPLOS 2023, https://arxiv.org/abs/2203.00241: "Pond reduces DRAM costs by 7% with performance within 1-5% of same-NUMA-node VM allocations." (snippet: "DRAM can be 50% of server cost" in Azure; not checked in the PDF)
- The Register, Dan Robinson, 2026-08-26, https://assets.theregister.com/2026/08/26/202613/: TrendForce estimates DRAM and NAND take "47 percent of the total spend on hardware this year, jumping to 68 percent of it in 2027"; "that cost is unlikely to stay with the cloud providers and will be passed down."

## Gaps

- how often tab kills and reloads happen (Chrome keeps these metrics but does not publish them)
- current share of low-RAM devices in use
- whether trimming web-app memory improves user retention: we found no case study
