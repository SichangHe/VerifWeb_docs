# The constellation's grant records match what happens to pipelines
(authored by agents)

Code: branch `oak-1proc-iso-grants` of the Servo fork, on top of b83728e43 of `oak-1proc-iso`; not merged.
Sanity script: `sanity_core.sh` here (`GRANT` variants).

## Question and answer
- the access rules in `isolation_core` were proved per grant; every theorem assumed that the constellation granted the right partition to the right event loop
- the bookkeeping behind the grants can be separated from the constellation's I/O: each decision depends only on the records and on new ids, and sending comes after it
- it is now one verified state machine, `GrantLedger`. The constellation has no other record of who may act for which site

## Design
- `GrantLedger` holds all event loops, workers, pipelines, their scopes, partitions and documents, and every id ever used. All fields are private
    - it contains `ScriptSenders`, the `LoopBinding` of each event loop and the `DocumentSite` of each pipeline, which were kept apart before
- an operation per event: `add_loop`, `add_workers`, `add_service_workers`, `add_namespace`, `add_client`, `open`, `open_child` (iframe), `open_popup`, `open_worker`, `close_pipeline`, `close_sender`
    - a refused one changes nothing and returns no grant
- grants are values that only the ledger makes (`ScopeGrant`, `WebviewGrant`: private fields)
    - messages to the network and storage threads carry these values, so a grant that was not issued cannot be written; a doc test checks that it does not compile
    - `ResourceThreads::granted` and `StorageThreads::granted` send the grant and return the channel of that scope. The functions that took any site are gone
    - gap: the types can be deserialized, which multiprocess mode needs. Nobody does so on purpose
- `DocumentPlan`: the site of a document, worked out before its event loop is chosen. For a redirect it can only be made from the pipeline that the navigation was in (`plan_move`), with the same parent
- `AuthorSite`: the site of the document that wrote another one. Only `GrantLedger::author` makes one with a site
- messages from script are compared with the sites in the ledger; what the constellation passes for them is ignored (`GrantLedger::admits`)

## Proved (165 verified, 0 errors; 100 before, same `lib.rs` built by cargo; no `assume`, `admit` or `external_body`)
Over any sequence of operations, in any order, also refused ones:
- `lemma_scope_keeps_its_partition`: one scope is only ever given one (private browsing, top-level site, site), also event loops' own channels and workers, and also after closing
- `lemma_grant_is_for_the_document`: what is issued for a pipeline is for the site of the document that it is opened for; its top-level site is that of the document around it, or its own if it is a top-level one; a popup gets the site of its opener
- `lemma_pipeline_record_matches_document`: for every open pipeline
    - the record equals what was issued for its scope
    - any URL that its event loop may claim, after any redirects, is of the granted site, or the grant is opaque, or the URL has no site
    - only its event loop can send messages as this document
- `lemma_closing_closes_scope`, `lemma_closed_scope_gets_nothing`: after the last document of a scope, or an event loop, is closed, nothing is ever issued for that scope again
    - a popup with the setting on shares the scope of its opener, so that scope is open until both are closed
- `lemma_closed_pipeline_gets_nothing`: nothing is issued in the name of a closed pipeline while its event loop lives
- `lemma_event_loop_keeps_one_partition` (split setting on): all pipeline channels that one event loop is ever given are of one partition, also those of closed pipelines
- `lemma_threads_hold_what_was_issued`: whatever partition the network and web storage threads have for a scope is the issued one, however late, repeated or lost the messages are
    - so "the grant message arrives first" is no longer needed for isolation. If it is late, requests are refused
- `lemma_event_loop_reaches_one_partition` (split setting on): these together. Whatever an event loop sends on any of its pipeline channels goes to one partition, or to an opaque one of that very scope. Assumes nothing about the grants
- the code of each operation does exactly what its specification says, and returns exactly the grants that the specification calls issued

With the split setting off (the default), one event loop can still hold several partitions of its site. The other theorems hold then, too.

Weakened variants: all 215 fail as they must (159 older ones, 56 new `GRANT` ones), each by a changed line of verified code or, for `spec:` and `theorem:`, by a theorem that no longer holds

## Still assumed
About the inputs of the ledger
- the mapping from URL to site (public suffix list)
- the constellation calls the operation that fits the event, with the right arguments [by reading]
    - the frame around a new pipeline, the sandboxing flags, private browsing, the URL, and which document wrote the content
    - that it calls `close_pipeline` and `close_sender` when these end. If it does not, records stay, but no wrong grant follows
- the URL and the "may read files" flag sent along with a network grant are those of the document. The site is proved, these two are passed through
After the ledger
- the channels made from a grant are sent to `grant.event_loop()`. One function makes them, and its two callers send them there [by reading]
- public or private threads are chosen by `grant.is_private()` [by reading]
- senders are stamped with the scope they were made for (`scoped_to`)
- shared workers get the channels of the scope issued for them. Which documents share a worker is decided by plain Rust, from the partition in the ledger
As before
- equality, hashes and, new, clones of the id and site types behave (derived)
- `verus!` erases to the code that was checked; the specifications of the standard hash tables
- one address space: a compromise that reads or writes arbitrary memory is not contained

## Changes in behavior
- popups and shared workers take "private browsing" from the pipeline, not from its event loop. These can differ only with the setting off, for a private iframe in a normal page
- `storage` events and broadcasts compare the same record
- an event loop whose channel is closed (it crashed) gets no new documents; a new one is made. Before, sending to it failed
- the initial document of an iframe keeps the partition it was given, instead of looking it up through its parents each time
- a pipeline that could not be started no longer leaves a record behind
- cost: one id of 4 bytes, in a hash set, is kept for every pipeline, worker and event loop ever made

## Tests
All on commit fe0ff10cc
- Verus: 165 verified, 0 errors. Weakened variants: 215 of 215 fail
- `servo-isolation-core`: 20 unit tests, 3 doc tests (grants cannot be made or changed outside) pass
- `servo-storage`: 15 + 26 pass. `servo-net`: 410 pass, 1 fails: `filemanager_thread::test_filemanager`, known to fail in full runs
- `cargo check -p servo` passes
- `site_isolation` page tests: 58 of 58 pass, with the split setting on and off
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
