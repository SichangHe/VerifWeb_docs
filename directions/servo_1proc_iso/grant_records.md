# The constellation's grant records match what happens to pipelines
(authored by agents)

Code: merged into branch `oak-1proc-iso` of the Servo fork.
Sanity script: `sanity_core.sh` here (`GRANT` variants).
To run it in parts at the same time, set SHARD. Allow 0.8 GB of memory for each of its JOBS.

## Question and answer
- the access rules in `isolation_core` were proved per grant; every theorem assumed that the constellation granted the right partition to the right event loop
- the bookkeeping behind the grants can be separated from the constellation's I/O: each decision depends only on the records and on new ids, and sending comes after it
- it is now one verified state machine, `GrantLedger`. The constellation has no other record of who may act for which site

## Design
- `GrantLedger` holds all event loops, workers, pipelines, their scopes, partitions and documents. All fields are private
    - it remembers every id of an event loop, a manager of workers or a scope, also after closing. Ids of pipelines are remembered only until their event loop closes
    - it contains `ScriptSenders`, the `LoopBinding` of each event loop and the `DocumentSite` of each pipeline, which were kept apart before
- an operation per event: `add_loop`, `add_workers`, `add_service_workers`, `add_namespace`, `add_client`, `open`, `open_child` (iframe), `open_popup`, `open_worker`, `close_pipeline`, `close_sender`
    - a refused one changes nothing and returns no grant
- grants are values that only a ledger makes (`ScopeGrant`, `WebviewGrant`: private fields). They say the scope, private browsing, top-level site and site
    - messages to the network and storage threads carry these values, so code outside `isolation_core` cannot write one down itself; a doc test checks that it does not compile. It can still get one from a second ledger or by deserializing, see "Still assumed"
    - `ResourceThreads::granted` and `StorageThreads::granted` send the grant and return the channel of that scope. The functions that took any site are gone
    - one function, `threads_for_grant`, chooses the public or private threads for every grant, from the grant itself
    - `PipelineGrant::scope_for(event loop)` gives the scope of a pipeline's grant, and nothing for another event loop. The constellation always goes through it first. `webview_grants()` also exposes the scope, without that check
    - event loops' own channels are granted no partition and no webview: nothing uses them for storage. Session storage is cloned for a popup on the channels of the popup's document
- `DocumentPlan`: the site of a document, worked out before its event loop is chosen. For a redirect the constellation takes it from the pipeline that the navigation was in (`plan_move`), with the same parent. That it does not call `DocumentPlan::load` there instead is by reading
- `AuthorSite`: the site of the document that wrote another one. Only `GrantLedger::author` makes one with a site
- messages from script are compared with the sites in the ledger; what the constellation passes for them is ignored (`GrantLedger::admits`)

## Proved (184 verified, 0 errors; 100 before, same `lib.rs` built by cargo; no `assume`, `admit` or `external_body`)
Over any sequence of operations, in any order, also refused ones:
- `lemma_scope_keeps_its_partition`: one scope is only ever given one (private browsing, top-level site, site), also event loops' own channels and workers, and also after closing
- `lemma_grant_is_for_the_document`: what is issued for a pipeline is for the site of the document that it is opened for; its top-level site is that of the document around it, or opaque if that is closed already, or its own if it is a top-level one; a popup gets the site of its opener
- `lemma_pipeline_record_matches_document`: for every open pipeline
    - its scope and partition were issued to its event loop, and no other partition was ever issued for that scope. The theorem does not say for which document the grant was issued
    - any URL that its event loop may claim, after any redirects, is of the granted site, or the grant is opaque, or the URL has no site
    - only its event loop can send messages as this document
- `lemma_closing_closes_scope`, `lemma_closed_scope_gets_nothing`: after the last document of a scope is closed, nothing is ever issued for that scope again. The scope of an event loop's own channels is granted once, when it is made
    - a popup with the setting on shares the scope of its opener, so that scope is open until both are closed
- `lemma_closed_pipeline_gets_nothing`: after an open pipeline is closed, whatever operations follow, nothing is issued in its name and it does not open again, as long as its event loop is not closed
- `lemma_event_loop_keeps_one_partition` (split setting on): all pipeline channels that one event loop is ever given are of one partition, also those of closed pipelines
- `lemma_threads_hold_what_was_issued`: whatever partition the network and web storage threads have for a scope is the issued one, however late, repeated or lost the messages are
    - so "the grant message arrives first" is no longer needed for isolation. If it is late, requests are refused
- `lemma_event_loop_reaches_one_partition` (split setting on): these together. Whatever an event loop sends on any of its pipeline channels goes to one partition, or to an opaque one of that very scope. Assumes nothing about the grants
- the code of each operation does exactly what its specification says, and returns exactly the grants that the specification calls issued, including whether they are for private browsing

### What others cannot change (module `others`)
A modest result: over any sequence of events by others, within the model below. B is one partition (private browsing, top-level site, site), "others" are all the rest
- `theorem_others_change_nothing`: between two events of B, whatever others do, in any number of events, leaves B's documents, event loops, grants at the threads and stored entries as they were
- `theorem_b_gets_the_same_answers`: so a request of B gets the same answer after them as before
- `theorem_others_cannot_make_b_refuse`: an operation of B that the ledger would do before is still done after, with the same grants. A new document is covered only if its event loop is already one of B's. Others cannot use up the ids that B's script makes; that the ids made by the constellation are new is assumed
    - exception: if B's frame is inside a page that is not B's, closing that page makes a new document of the frame opaque
- the rules for grants, network and storage in it are those that Servo runs. `lemma_witness` shows that the conditions can be met: a page of B writes, loads a cross-site iframe by script, the iframe asks for B's entry and is refused, and B reads what it wrote

Limits, needed to read these theorems right
- only with the split setting on. It is off by default
- it counts as an event of B, about which nothing is said, WHOEVER CAUSES IT, if a document of B is opened, navigated or closed, an event loop of B is stopped, a grant of B is delivered, or a channel of B is closed. So a page of A that opens B with a URL of its choice, or navigates or closes it, is not covered. The web allows this; it is what a malicious site would use
    - this is looser than the code, where a script can close only its own document, its frames and what is in them, and its own tab, or replace documents by navigation and history
- everything that the event loops of B cause is an event of B
- service workers are first-party: a frame of B's site inside a page of A can register B's service worker, or use one that exists, and act through it on B's first-party partition. Registering counts as an event of B; using one is not in the model
- copying session storage to a popup is left out. The code copies that of all sites in the tab, so a popup that A opens can write entries of an iframe of B
- the user or the embedder clearing or setting stored data is not in the model. Scripts cannot send those messages
- a frame sent to `about:srcdoc` without content is turned into a blank opaque page by `content_of_script_load` in the constellation, before the verified `load_content`. That step is by reading, not proved
- messages between documents are left out: postMessage, ports, broadcasts, `storage` events
- an opaque partition cannot be B. So, read in the other direction, nothing is said about what sandboxed documents are protected from
- stored data is modelled as one table by partition; time, sizes and counts are not in it. Channels cannot be forged
- which messages cause which operation, with which checks of the sender, is written down in `actor_ok` by reading the constellation

Not proved: a theorem about two runs that differ only in what A does, and give B the same results. It was written down and dropped: the same ways of A to influence B have to be excluded, and beyond the three theorems it adds mostly the renaming of ids

With the split setting off (the default), one event loop can still hold several partitions of its site. The other theorems hold then, too.

Weakened variants: all 263 are refused as they must be. Verus refuses 246 (159 older ones, 68 `GRANT` ones, 19 `OTHERS` ones), each by a changed line of verified code or, for `spec:` and `theorem:`, by a theorem that no longer holds. The text check of the script refuses the 17 `ATTR` ones

An independent tester changed the code in 11 ways (Dec 24). Verus accepted 3; all are refused now:
- `add_client` that always refuses: its contract did not say when it must succeed. It does now, and so does that of `GrantLedger::add_namespace`, which had the same gap
- an endless loop behind `exec_allows_no_decreases_clause`, and other code for cargo behind `cfg(not(verus_keep_ghost))`. Verus alone still accepts these. Later the tester added code that release builds leave out (`cfg(debug_assertions)`). `sanity_core.sh` now refuses every attribute that is not on its list, trusted code, and code outside `verus!`. So a Verus run alone is not enough: run the script, too
- a second tester hid such code from the first version of the check, with raw strings and nested comments. The core may now have no string, character or block comment except the license, only the macro `seq!`, only listed imports, and nothing after `verus!` but the tests. It is still a check of the text, not a proof
- known and left: `source` may refuse a message of class `Sourceless` without a reason. The constellation handles that case

## Still assumed
About the inputs of the ledger
- the mapping from URL to site (public suffix list)
- the constellation calls the operation that fits the event, with the right arguments [by reading]
    - the frame around a new pipeline, the sandboxing flags, private browsing, the URL, and which document wrote the content
    - that it calls `close_pipeline` and `close_sender` when these end. If it does not, records stay, but no wrong grant follows
- the URL and the "may read files" flag sent along with a network grant are those of the document. The site is proved, these two are passed through
After the ledger
- the channels made from a grant are sent to the event loop that `granted_threads` was called with. It refuses if the grant is for another one; that its two callers then send them there is by reading
- `threads_for_grant` gives the private threads for private grants, else the public ones [by reading, one `if`]
- there is only one ledger. `GrantLedger::new` is public, so other code in the process could make a second one and issue grants with it. Only the constellation and tests call it [by reading]
- nobody deserializes a grant from made-up bytes. The types can be deserialized, which multiprocess mode needs
- senders are stamped with the scope they were made for (`scoped_to`)
- shared workers get the channels of the scope issued for them. Which documents share a worker is decided by plain Rust, from the partition in the ledger
As before
- equality, hashes and, new, clones of the id and site types behave (derived)
- `verus!` erases to the code that was checked; the specifications of the standard hash tables
- one address space: a compromise that reads or writes arbitrary memory is not contained

## Changes in behavior
- popups and shared workers take "private browsing" from the pipeline, not from its event loop. These can differ only with the setting off, in both directions: a private pipeline in an event loop made for a public one, or the reverse
- `storage` events and broadcasts compare the same record
- an event loop whose channel is closed (it crashed) gets no new documents; a new one is made. Before, sending to it failed
    - only once all copies of its sender are gone. Its dedicated workers hold copies, so until they end it can still be chosen, as before
- the initial document of an iframe keeps the partition it was given, instead of looking it up through its parents each time
- a pipeline that could not be started no longer leaves a record behind
- if the sender of a new shared worker manager cannot be made, no worker manager is recorded; one scope id is used up
- cost: one id of 4 bytes, in a hash set, is kept for every event loop, manager of workers, and scope ever made: one per pipeline with its own channels, and one per `new SharedWorker()`, also if that worker runs already

## Tests
After the tester's findings
- Verus: 184 verified, 0 errors. Weakened variants: 254 of 254 refused, run in parts. After the text check was made stricter: all 17 `ATTR` ones refused, and it lets the unchanged file and the 246 others through to Verus. Verus was not run on those 246 again, as `lib.rs` is the same. `servo-isolation-core`: 20 unit tests, 3 doc tests pass
- only contracts and a comment changed, nothing that Servo runs, so the other tests were not run again

Module `others`, commit c5d60b5c2 on top of baa1874ee
- Verus: 184 verified, 0 errors. Weakened variants: 243 of 243 fail. `servo-isolation-core`: 20 unit tests, 3 doc tests pass, built alone from the same file
- it changes nothing that Servo runs: `lib.rs` before and after, with all macros expanded and comments removed, is the same code. So the other tests were not run again
- the proof of `lemma_port_held_only_by_delivery` failed when the module was added, without a change to it. It has a helper lemma now

Before that, all on commit bd54bbb44, after the fixes from an independent review of fe0ff10cc
- Verus: 164 verified, 0 errors. Weakened variants: 224 of 224 fail
- `servo-isolation-core`: 20 unit tests, 3 doc tests (grants cannot be made or changed outside) pass
- `servo-storage`: 15 + 26 pass. `servo-net`: 410 pass, 1 fails: `filemanager_thread::test_filemanager`, known to fail in full runs
- `cargo check -p servo` passes
- `site_isolation` page tests: 58 of 58 pass, with the split setting on and off
- no page test covers private browsing or a crashed event loop
- not run: WPT, multiprocess mode, memory and speed
- logs: `data/servo_1proc_iso/grant_records_logs`

## Map: where the records changed before (b83728e43)
Records
- `partition_sites`: pipeline → scope, top-level site, site
- `Pipeline::document_site`: site of the document that the pipeline was made for
- `LoopBinding` in each `EventLoop`: which partition the loop may hold
- `ScriptSenders`: pipeline → event loop, id namespaces, workers and their documents

| Event | Function | Records | Grants sent | Needed by the theorems |
|---|---|---|---|---|
| new event loop | `EventLoop::spawn` | sender, namespace, empty binding | none yet; its own channels are opaque | id is new |
| any navigation | `new_pipeline`, `scoped_pipeline_threads` | partition, binding, home, document site | network and web storage for the new scope; the loop's own channels | site is that of the document; top-level site is that of the parent; loop is bound to the same |
| redirect or sandboxed response | `handle_move_navigation_msg`, then `new_pipeline` | as above, document site from the old pipeline | as above | each hop has a new scope for its own site |
| first about:blank of an iframe | `handle_script_new_iframe` | home, document site; no partition: looked up through the parents each time | none, uses the parent's channels | same scope, partition and loop as the parent |
| first about:blank of a popup | `handle_script_new_auxiliary` | split off: as a navigation; split on: copy of the opener's partition | off: new scope; on: the opener's scope may name the new webview | site is that of the opener |
| shared worker connects | `connect_shared_worker` | none for its scope | network, partition of the document | scope is new |
| first service worker of an origin | `handle_serviceworker_algorithm` | sender | network, (site, site) of the origin | not from private browsing; origin is that of the document |
| pipeline ends | `handle_pipeline_exited` | partition and document site dropped, home kept | none | nothing new for that scope |
| last sender of a loop or worker dropped | `handle_script_channel_closed` | sender, homes, namespaces dropped | none | nothing new for that loop |

What each theorem needs from the records
- `StorageGrants`, `NetGrants` (first grant wins): the first grant for a scope is the right one
- `lemma_split_loop_one_partition`: all grants for channels that a loop gets were accepted by its `LoopBinding`
- `DocumentSite` lemmas: the granted site is `granted()` of the document that the pipeline is for
- `lemma_admitted_origin_is_granted`: the site that a message is compared with is the granted one

Weak spots found while reading, none shown to be reachable
- the four records are kept apart, nothing ties them together
- a failed `Pipeline::spawn` leaves its `partition_sites` entry behind
- popups and shared workers take "private browsing" from the event loop, not from the pipeline. With split off, these can differ
- any holder of the unscoped senders can send any grant: all fields are public
