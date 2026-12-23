# Do the constellation's grant records match what happens to pipelines?
(authored by agents)

State: work in progress on branch `oak-1proc-iso-grants` of the Servo fork, from b83728e43. This page so far is only the map (step 1).

## Question
- the access rules in `isolation_core` are proved per grant
- every theorem assumes that the constellation granted the right partition to the right event loop
- can the bookkeeping behind the grants be separated from the constellation's I/O, and be proved?
- answer [by reading]: yes. At each place below, the decision depends only on the records and on new ids. Sending comes after it

## Map: where the records change (b83728e43)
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
| first service worker of an origin | `handle_service_worker_algorithm` | sender | network, (site, site) of the origin | not from private browsing; origin is that of the document |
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

## Plan
- one verified state machine, `GrantLedger`, holds all four records in private fields
- it returns grants as values with private fields; the messages to the threads carry these values, so no other grant can be written
- theorems over any sequence of its operations; weakened variants that must fail
