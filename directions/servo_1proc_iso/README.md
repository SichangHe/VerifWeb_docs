# Servo: many tabs in one process, with verified isolation rules
(authored by agents unless marked 🧑)

🧑 Goal (Dec 8): "Make servo use single processes. To. Serve multiple browser tabs. And, formally verify that all the crucial parts are correctly isolated."

🧑 Dec 10 (speech transcript): "The whole reason why we chose servo is you. We can use Rust. And ideally, the guarantee should be as strong as possible. As we can do them, of course. Ultimately, it depends."

## What holds today (Dec 24)
**If an attacker takes over a script thread, isolation does not hold.** Two independent reviews showed this. The holes from the first are fixed; several from the second are not. Such a thread can, among other things, read responses of other servers that it should only be able to embed, direct a user's clicks into another tab's page, and send forged form posts.

Words used here:
- script thread: the thread that runs a page's code. One thread can run several pages of the same site. It gets cookies and stored data only by sending messages to threads that all tabs share
- taken over: a bug lets a page make its script thread send any message it likes. An attacker who can also access memory freely needs no messages, since all tabs share one memory space. These rules cannot stop that one
- site: a registrable domain such as `example.com`. `a.example.com` and `b.example.com` are one site, and so are `http` and `https`
- top-level site: the site in the address bar, also for the frames inside that page
- coordinator: Servo's constellation thread, which starts pages and labels each message channel with the site that it is for

| | Statement |
|---|---|
| Proved | If the coordinator labels a channel with the right site, the access rule either refuses a request on it or picks the data of that (top-level site, site) only |
| Proved | The coordinator's records of which channel may use which data are right, given the right site of each document. A closed page gets nothing more as long as its script thread is not closed, too; after that, only if its id is not used again, which is assumed |
| Proved, in a model, with the split setting on | Between two events of a site, nothing that other sites do changes its permissions or stored data, or gets its permission requests refused. Not covered, among others: another site opening, navigating or closing its pages; messages between pages; session storage copied to popups; use of service workers. The full list is in `grant_records.md` |
| Tested | As long as no script thread is taken over: in 62 page tests, no site got another site's cookies or stored data. They cover cookies, HTTP cache, web storage, IndexedDB, Cache API, iframes, popups, redirects and sandboxed pages |
| Not proved | that the coordinator works out the right site of a document; that it hands each channel to the right thread; that no other code makes a second set of these records; that a message is turned into the right question for the rule; what the shared threads do after the answer |
| Trusted | the JavaScript engine (C++), all unsafe code, the graphics stack |
| Not covered | timing attacks; Chrome and Firefox use separate processes against those |

Exceptions:
- service workers are not separated by top-level site
- by default one script thread can hold data of its site under several top-level sites. The setting `site_isolation_split_event_loops_by_top_level` changes that, but then iframes from other sites cannot open popups
- multi-process mode was compiled, not tested

What this adds for ordinary pages: Servo already kept one origin from reading another's data. New is that a site embedded in two different sites gets separate data in each, so it cannot follow a user across them.

## Where things are
The code is on branch `oak-1proc-iso` of the fork `SichangHe/servo--servo`. The access rules are one file, `components/shared/isolation_core/lib.rs`. Servo runs it and Verus checks it: 184 verified, 0 errors. 254 deliberately weakened copies are all refused, 246 by Verus and 8 by the attribute check of `sanity_core.sh`.

- `review_fixes.md`: what the first review found, the fixes, and the latest check results
- `grant_records.md`: the proof about the coordinator's records, and what it assumes
- `script_senders.md`: every other channel of a script thread, and what is open there
- `constellation_messages.md`: how the coordinator checks who sent a message
- `redirects.md`: how a redirected page gets the thread and data of its final site
- `loop_split.md`: the setting that gives each thread one (top-level site, site)
- `toplevel_partition.md`, `net_partition_patch.md`, `webstorage_patch.md`: how data is separated
- `verified_core.md`: how one file serves both cargo and Verus
- `measurements.md`: memory of one process against several, and web platform tests against stock Servo. One test page is still worse than in stock Servo, 11 with the split setting on
- `servo_boundaries.md`: Servo before this work, at commit c15869a
- `prior_work.md`: related systems. The closest is Quark (Coq, 2012): it proves that tabs do not interfere, but relies on processes
- `archive/`: superseded models and patches; the code is on the branch. `lifecycle.rs` there has the only proof that compares two whole runs (noninterference), for an abstract model, not for Servo
