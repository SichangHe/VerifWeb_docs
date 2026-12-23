# Messages from script to the constellation: the channel says who sends
(authored by agents)

Code: branch `oak-1proc-iso` of the Servo fork, on top of the commit described in `redirects.md`.
Sanity script: `sanity_core.sh` here (44 old + 35 new `MSG` / `PORT` variants).

## Gap it closes [F]
- before: all script threads shared one channel; every message named its own pipeline and webview, and nothing checked them
    - a compromised loop could navigate, close or retitle another loop's page, post messages as any origin, take over message ports
- now: the sender is known from the channel; what the message says is a claim that is checked

## Design
- one sender per script event loop, and one per shared worker manager and per service worker manager
    - stamps each message with a `ScriptEventLoopId`; dedicated workers and worklets use the sender of their document's loop
    - the stamp is added by a callback in the sending thread, then all go into one queue: order between senders is kept
        - a forwarder thread per sender, as for storage, would let a port's arrival overtake its departure
    - last copy dropped: the constellation forgets the sender's pipelines, ports routers and wake locks
- `script_messages.rs` in the constellation
    - records where each pipeline lives (its "home"), when the constellation places it
    - `script_message_claims`: reduces a message to claims; a match without wildcard, so a new message does not compile until considered
    - `isolation_core::ScriptSenders::admits` decides; a refused message is logged, and answered with "none" if the sender waits
    - the webview is taken from the record, not from the message
- ids that script makes up (iframes, ports, routers) must be in an id namespace that the constellation gave to this sender
    - workers now ask for their namespace on their own channel
- message ports: guessable ids, so holding a port is recorded
    - creator holds it; another loop only after a holder has sent it in a message and the constellation has delivered that
- iframe navigated by another loop: the parent's loop has to start it
    - the constellation keeps the navigation and tells the parent's loop only a random key, good for one use; before the review the parent saw and could rewrite all of it
- storage refusals no longer panic the script thread
    - reads give null, 0 or nothing; `setItem` throws `SecurityError`; `removeItem` and `clear` do nothing
    - a refused cookie read or history state gives nothing

## Every message
- all: source pipeline checked to live in the sending loop; webview taken from the record
- W: shared and service workers may send it too, naming a document that is connected to them
- origin and referrer checks are by site (registered domain) unless "exact"
- "exact": equal to the origin that the constellation holds for the document; an opaque (sandboxed) document has none. But that origin comes from the URL that the loop reports, which is only checked by site

| Message | Now checked | Names another loop's object, by design | Still trusted |
|---|---|---|---|
| `LoadUrl` | creator pipeline, origin, referrer; "initial about:blank" only with that URL | | target URL, method, body, headers, policies, sandbox flags. Content in the message runs only with its author's origin |
| `ScriptNewIFrame`, `ScriptLoadedURLInIFrame` | parent pipeline; iframe is the sender's or new; new pipeline id is unused and in its namespace; old pipeline is of that iframe; as `LoadUrl` | initiator in another loop, only by the key of its navigation | as `LoadUrl`, sizes, iframe sandbox flags |
| `CreateAuxiliaryWebView` | opener is the sender's; as `LoadUrl` | | as `LoadUrl` |
| `RemoveIFrame`, `IFrameSizes` | the sender's document contains the iframe | the child may live in another loop | sizes |
| `SetFinalUrl`, `NavigatedToFragment`, `PushHistoryState`, `ReplaceHistoryState` | URL is of the pipeline's site; state id is the current one or in its namespace | | path and state within the site |
| `MoveNavigation` | random key of the navigation, URL chain (`redirects.md`) | | Location, headers, policies |
| `TraverseHistory`, `JointSessionHistoryLength` | own webview; marked as from script | moves documents of other loops in the same tab | distance |
| `AbortLoadUrl`, `LoadFinished`, `ActivateDocument`, `DiscardDocument`, `PipelineExited` | source only | | that it is true |
| `DiscardTopLevelBrowsingContext` | sender's document is the top one | | |
| `PostMessage` | source pipeline, source origin; target in the same browsing context group; ports held | target window | data |
| `FocusRemoteBrowsingContext` | same group | target window | operation |
| `FocusAncestorBrowsingContextsForFocusingSteps` | child is an iframe of the sender | ancestors | sequence number |
| `ForwardKeyboardScroll` | target is the real parent | parent document | scroll |
| `GetTopForBrowsingContext`, `GetChildBrowsingContextCount`, `GetChildBrowsingContextId`, `GetBrowsingContextInfo`, `IsCurrentlyFullyActive`, `GetDocumentOrigin`, `GetDocumentOriginDetails` | same group | window proxies: parent, opener, top, frames | |
| `ConnectSharedWorker` | worker's origin, referrer, top-level site; ports held | shared worker | script URL, policies |
| `ServiceWorkerAlgorithm` | storage key (exact); scope, script and client URL of that origin; referrer; creator pipeline; its channel is replaced by the workers' own | | policies |
| `ServiceWorkerStateUpdateDone` | client pipeline is the sender's | worker id | that it is done |
| `ForwardDOMMessage` (to a service worker) | source pipeline, origin, scope of that origin; ports held | service worker | data |
| `NewMessagePort`, `NewMessagePortRouter`, `RemoveMessagePortRouter` W | port new in its namespace; router new or its own | | callback |
| `CompleteMessagePortTransfer`, `MessagePortTransferResult`, `MessagePortShipped`, `EntanglePorts` W | ports held; router its own | | that the transfer worked |
| `DisentanglePorts`, `RerouteMessagePort` W | holds the port or its other end; ports in the data held; origin, unless passing on what a held port received | other end of the port | data; origin when passing on |
| `NewBroadcastChannelRouter`, `RemoveBroadcastChannelRouter`, `NewBroadcastChannelNameInRouter`, `RemoveBroadcastChannelNameInRouter`, `ScheduleBroadcast` W | origin (exact); router new or its own; no ports in the data | same-origin receivers of the partition | name, data |
| `BroadcastStorageEvent` | URL's origin is the source's (exact) | same-origin documents of the partition | key and values |
| `RegisterWorkerAnimationFrameProvider`, `UnregisterWorkerAnimationFrameProvider`, `ChangeWorkerAnimationFrameProviderState` | worker unknown or of the sender | | state |
| `FinishJavaScriptEvaluation` | the constellation asked this loop; once | | result |
| `ReportMemory`, `TriggerGarbageCollection` | document is a Servo-internal page. The memory profiler's own channel, which had skipped this, is now limited, too | | |
| `TitleChanged`, `MediaSessionEvent` | the pipeline named inside is the sender's | | content |
| `AcquireWakeLock`, `ReleaseWakeLock` | counted per sender; one cannot release another's | | |
| `LogEntry` W | no source needed; loop id comes from the channel | | thread name, text |
| `RequestPipelineNamespace` W | no source needed; recorded for the sender | | |
| `CreateCanvasPaintThread`, `RequestAdapter`, `GetWebGPUChan` W | source only | | size, options, ids sent later to canvas and WebGPU threads |
| `RegisterInterest`, `UnregisterInterest`, `ChangeRunningAnimationsState`, `RespondToScreenshotReadinessRequest`, `AddTupleToUpgradeInsecureNavigationsSet` | source only | | content |

## Verified (Verus 0.2026.12.06, `71 verified, 0 errors`, same `lib.rs` built by cargo)
- `admits` returns exactly its spec: source is allowed for this sender and class of message, and every claim holds
- registration keeps earlier facts: a pipeline's home, a namespace's owner and a sender's kind never change while the sender exists
- `lemma_only_home_speaks_for_pipeline`: an admitted message names as source a pipeline that lives in the sender, or comes from workers that this document uses
- `lemma_admitted_origin_is_granted`: a claimed origin with a site is of the site the pipeline was granted
- `lemma_new_ids_are_disjoint`: two senders cannot both be allowed to make up the same id
- `lemma_unsent_port_stays_private`, `lemma_port_held_only_by_delivery`: over any sequence of steps, incl. closing ports, a loop gets a port only by delivery after a holder sent it
    - `lemma_delivered_port_moved`: each delivery needs a new send, and then only the receiver may use the port
    - `lemma_closed_port_is_inert`: a closed port can be used by nobody
- `ScriptSenders::forget` has a full spec: exactly the sender, its pipelines and its namespaces are removed (`lemma_forgetting_changes_no_other_sender`, `lemma_forgotten_sender_is_gone`)
- `lemma_unsent_port_stays_private` needs that one loop alone created the port. `lemma_admitted_ports_have_one_creator` derives this from the claim that each `NewMessagePort` must pass
    - assumed: the constellation never gives a namespace out twice (it counts up, `next_pipeline_namespace_id`), and creates ports only for accepted `NewMessagePort` messages (by reading)
- since the review: more facts are claims checked in the core: new pipeline ids, exact origins, top-level sites, ids of new objects
- `sanity_core.sh`: all 159 variants fail Verus

## Tests
- page level, `components/servo/tests/site_isolation.rs`: 32/32, one test per process, software rendering under Xvfb; new:
    - a "compromised" b.test iframe sends forged messages about the a.test page around it, through a test-only binding; split preference on and off
        - kinds: navigations; title, URL and history; closing; posted and broadcast messages; ports
        - each sent with the victim's pipeline as source, and with its own as source but the victim's inside
        - the page is unchanged and its port still works; own messages of the same kind do work (navigations, posts)
    - workers, ports, broadcast, window proxies, history with real pages; iframe that navigates itself; service worker with a returned port
    - with warnings on: nothing refused on any page that does not forge
    - these did not vary content in the message, `srcdoc` or passed-on navigations, so they said nothing about review findings 1, 5 and 6. Separate attack tests now do, see `review_fixes.md`
- temporary faults, not committed
    - constellation ignores the verdict: all 10 forging tests fail
    - every storage request names a foreign origin: empty results and `SecurityError`, no crash
- `cargo test -p servo-isolation-core`: 11/11; `-p servo-storage`: 15 + 20; `-p servo-net --test main partition`: 6/6; `cargo check -p servo`: passes
- not tested: multiprocess mode (only compiled), private browsing, WebGPU, media session, wake locks, web-platform tests

## Open
- a compromised loop can still, within its own rights
    - start navigations to any URL with chosen method, body, headers, policies and sandbox flags
    - lie about its own site: any origin or URL of it, also of a sibling subdomain
    - claim that a navigation comes from the embedder (`LoadOrigin`): script needs it for "open in new tab" clicks and devtools
    - annoy its tab and group: focus, history traversal, messages with any data
- [I] a target of `PostMessage` is not told apart by whether the sender could have found the window; same group is enough
- ports
    - what a service worker ships counts as delivered to all loops that use it: it sends to pages directly
    - a loop that once held a port can still pass messages on to it, and their origin is trusted
- workers of one manager (one origin) share a sender, so they can speak for each other's connected documents
- service workers: one manager per origin, shared between partitions and between private and normal browsing
    - its other channel (`ServiceWorkerManagerMsg`) still names its origin itself
- other channels of script: see `script_senders.md`
- not verified: reduction of messages to claims, that the constellation records homes and deliveries correctly, URL to site mapping
- one address space: a compromise that reads or writes arbitrary memory is not contained
