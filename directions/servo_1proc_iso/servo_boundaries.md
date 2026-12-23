# Servo single-process multi-tab: state sharing and isolation boundaries
(authored by agents)

Paths are relative to `src/components/` unless noted. [F]=read in code, [I]=inference (unverified).
Not covered (not read): SpiderMonkey internals, webrender, WebXR, devtools, bluetooth, media.

## 1. Process model

[F] Multiprocess is opt-in at runtime. `config/opts.rs:256`: `multiprocess: false,`. servoshell
CLI flag `--multiprocess` (`ports/servoshell/prefs.rs:484-486`); if the cargo feature is off it is
rejected (`prefs.rs:760-762`: "IPC was disabled at compile time").
[F] Cargo feature `multiprocess` is in servo's default set (`servo/Cargo.toml:21`), so the code is
compiled in but inactive unless the flag is passed.
[F] Event-loop spawn picks thread vs process (`constellation/event_loop.rs:107-114`):
`if opts::get().multiprocess { Self::spawn_in_process(...) } else { Self::spawn_in_thread(...) }`.
In thread mode, `STF::create(...)` runs a script thread (`event_loop.rs:132`).
[F] `EventLoop` = constellation's handle to one script thread (`event_loop.rs:19-30`); fields:
`script_chan`, `id`, `is_private`. Dropping it sends `ExitScriptThread` (`event_loop.rs:34-40`).

Mapping of tabs to threads:
- [F] One Constellation (`constellation/constellation.rs`, 6840 LOC) owns `webviews:
  FxHashMap<WebViewId, ConstellationWebView>` (:387), `pipelines` (:470), `browsing_contexts` (:475).
- [F] A new top-level webview always gets a fresh group (`constellation.rs:3693-3696`):
  `Rc::new(RefCell::new(BrowsingContextGroup::default()))`. So two tabs never share a group
  unless one was opened by `window.open` (`:4033-4113`, reuses the opener's group).
- [F] Grouping rule: `BrowsingContextGroup.event_loops: HashMap<Host, Weak<EventLoop>>` (:262),
  keyed by registered domain (eTLD+1). Doc comment (:256-261): same-eTLD+1 scripts in one group
  must share an event loop because of `document.domain`.
- [F] Lookup/creation: `get_event_loop_for_new_pipeline` (:934), `get_or_create_event_loop_for_new_pipeline`
  (:980-1010). Rules: sandboxed-origin => never reuse (:941-946); about:blank/srcdoc => creator's
  or parent's loop (:951-968); else lookup by (webview's group, eTLD+1) (:975); miss => `EventLoop::spawn`.
- [F] Result: script thread = one per (browsing-context-group, eTLD+1), not per origin, not per tab.
  Each script thread owns its own SpiderMonkey `Runtime` (`script/event_loop/script_thread.rs:882`
  `Runtime::new(...)`; workers: `dom/workers/dedicatedworkerglobalscope.rs:489`, `sharedworkerglobalscope.rs:302`).
- [F] Layout: lives inside the script thread (layout factory passed to `STF::create`, `event_loop.rs:133`) [I: not a separate thread].
- [F] Net/storage threads are NOT per tab. Exactly two sets, public and private, created once:
  `net/resource_thread.rs:89-129` returns `(public, private, runtime)`; `storage/storage_thread.rs:68-83`
  `new_storage_threads` returns `(private, public)`. Chosen per event loop by `is_private`
  (`event_loop.rs:65-74`).
- [F] Painting, webgl, webgpu, font service, image cache are shared services (see section 2).

## 2. Shared state across tabs (single process)

Net: one `ResourceManager` thread; two `HttpState` objects (`net/resource_thread.rs:210-260`).
- [F] `HttpState` (`net/http_loader.rs:134-144`): `hsts_list, cookie_jar, http_cache, auth_cache,
  cors_cache, history_states, client, override_manager`. Public one is loaded from disk
  (`auth_cache.json`, `hsts_list.json`, `cookie_jar.json`, `resource_thread.rs:206-216`).
- Cookie jar: [F] keyed by URL/domain only (`net/cookie_storage.rs`, `cookies_for_url(&ServoUrl, ..)` :353).
  No top-level-site key. Shared by all tabs in the public state. [I] cross-site tracking via cookies is possible; also by design in the spec absent CHIPS/3p blocking.
- HSTS: [F] one list per state, global by host. Spec-conformant (HSTS is not partitioned).
- Auth cache: [F] one `RwLock<AuthCache>` per state, shared across tabs [not read: key shape].
- HTTP cache: [F] `CacheKey { url: ServoUrl }` only (`net/http_cache.rs:110-113`). Not partitioned
  by top-level site. [I] allows cache-timing / history probing across tabs (the classic XS-Leak).
- CORS cache: [F] IS partitioned: `network_partition_key: NetworkPartitionKey` (`net/fetch/cors_cache.rs:60,86-106`).
- Network partition key: [F] `type NetworkPartitionKey = Option<Site>` (`shared/net/request.rs:32-34`),
  plumbed in script (window.rs, document.rs, workers), but `net/http_loader.rs:2213`:
  `// TODO Step 5. Let networkPartitionKey be the result of determining the network partition key`.
  [F] The only consumer found in `net/` is the CORS cache. [I] cookies, HTTP cache, connection pool
  (`client: ServoClient`, one per state), auth cache, HSTS are unpartitioned.
- Connection pool / TLS sessions: [F] one `ServoClient` per state (`http_loader.rs:141`); [I] shared across tabs,
  so TLS-session/h2 connection reuse crosses sites.
- Cert-error overrides: [F] `override_manager` one per state; [I] shared across tabs.
- Private mode: [F] second `HttpState` with empty hsts/cookies/auth and `HttpCacheAssignment::Private`
  (`resource_thread.rs:236-251`). [F] `is_private` is hard-coded `false` for new webviews
  (`constellation.rs:3688`) and for the reload-after-crash path (`:3443`); it is only inherited from
  the parent (`:3898, :3994`). [I] Private browsing is unreachable from the embedder API today.
- Blob/file tokens: [F] one `filemanager` in the single ResourceManager (`resource_thread.rs` ~ :280), revocation channels shared. [not read in depth]

Storage:
- localStorage/IndexedDB/Cache API/client storage: [F] one set of threads per public/private.
  Keys are origin only: `local_storage_origin` returns `origin.ascii_serialization()` (`storage/client_storage.rs:80-85`);
  web storage `origin_descriptors: FxHashMap<String,..>` (`storage/webstorage/mod.rs:72`);
  `IndexedDBDescription { origin: ImmutableOrigin, .. }` (`storage/indexeddb/mod.rs:69-70`).
  No top-level-site component. [I] No third-party storage partitioning: an iframe of B under A and
  under C shares storage. Same as classic browsers pre-partitioning.
- sessionStorage: [F] keyed by webview: `Shed::Session(BrowsingContextId::from(webview))`
  (`client_storage.rs:60-62`) and `session_data: FxHashMap<WebViewId, FxHashMap<ImmutableOrigin, ..>>`
  (`storage/webstorage/mod.rs:212`). Properly per-tab.
- Shared workers: [F] manager keyed `(origin, is_private)` (`constellation.rs:2258`), not by webview or group.
  [I] A shared worker is shared across tabs by origin; spec-correct (same storage key) but a cross-tab channel.
- BroadcastChannel: [F] in constellation (`constellation/broadcastchannel.rs`, 126 LOC) [not read: whether keyed by origin only].

Rendering/resources:
- Image cache: [F] `ImageCacheFactoryImpl` (`net/image_cache.rs:810`), per-script-thread cache created by `create` (:829);
  [F] `svg_id_image_id_map` is `Arc<Mutex<..>>` (:873) shared. [I] cache per script thread, so cross-site sharing only within one (group, eTLD+1).
- Fonts: [F] one `SystemFontService` thread (`fonts/system_font_service.rs:61`), maps keyed by `PainterId` (:66,75,81);
  `FontContext` carries `webview_id: Option<WebViewId>` (`fonts/font_context.rs:725`). [I] System fonts are shared (fingerprinting surface, not data leak); web fonts are per FontContext.
- Canvas: [F] `canvases: FxHashMap<CanvasId, Canvas>` in one paint thread (`canvas/canvas_paint_thread.rs:26`). Keyed by id only.
- WebGL: [F] one `WebGLThread`, `contexts: FxHashMap<WebGLContextId, GLContextData>` (`webgl/webgl_thread.rs:234`),
  `device_map: HashMap<PainterId, Rc<Device>>` (:230). [I] GPU memory/driver shared by all tabs; isolation is by id unguessability only (capability = ids sent over channels).
- WebGPU: [F] per-group map `webgpus: HashMap<Host, WebGPU>` (`constellation.rs:266`, use :2389), but the wgpu thread
  keys `devices: FxHashMap<DeviceId, PipelineId>` (`webgpu/wgpu_thread.rs:42`). Better scoped than canvas/webgl.

JS engine:
- [F] One process-global `JSEngine` handle: `static JS_ENGINE: Mutex<Option<JSEngineHandle>>` (`script/engine/handle.rs:11`).
- [F] One `Runtime` (so one SpiderMonkey `JSContext`, one GC heap/zone set) per script thread. Different
  (group, eTLD+1) => different runtime => no shared JS heap. Same (group, eTLD+1), different origins
  (e.g. `a.example.com` vs `b.example.com`) => same runtime and same thread.
- [I] Cross-origin isolation inside one runtime relies on SpiderMonkey compartments/wrappers and Servo's
  `Window`/`WindowProxy` cross-origin proxy handlers, not on a process boundary. A SpiderMonkey/Servo DOM bug
  (memory-unsafe `unsafe` code, JS bindings) is exploitable across origins that share a thread; across tabs only if they share a group+eTLD+1.
- [F] Thread-locals: `script_thread.rs` uses `with_script_thread(...)` accessor [thread-local]; per-thread, not shared.
- [F] Process-wide static in script: `window_named_properties.rs:39` (`LazyLock`, immutable handler). No mutable shared statics found in `script/*.rs` by grep. [not exhaustive over `script/dom`]

Constellation tables (the only global coordinator):
- [F] `webviews`, `pipelines`, `browsing_contexts` all in one `Constellation` (single thread, `Rc<RefCell<..>>`).
  `webdriver_load_status_senders: FxHashMap<WebViewId,..>` (:482). `EventLoop` is `!Send` via `PhantomData<Rc<()>>` (`event_loop.rs:29`).
- [F] Cross-tab ids: `PipelineNamespaceId` allocated per event loop (`event_loop.rs:93`); ids are global counters/UUIDs.
- [F] Channel layer: `GenericSender` switches between crossbeam (in-process) and IPC; in-process variants panic if seen
  in multiprocess mode (`shared/base/generic_channel/mod.rs:129,175,519,563`). [I] In single-process mode, messages are
  not serialized, so the Rust type system, not a serialization boundary, is the only barrier: a script thread holding a
  clone of `script_to_constellation_sender` (closed for this one on the fork: `constellation_messages.md`), `resource_threads`, `storage_threads` can send ANY message those APIs accept.

Embedder/WebDriver: [F] webview ids route constellation messages; embedder API is `servo/webview.rs` (1236 LOC) over `servo/servo.rs` (1645 LOC).
[I] The embedder is fully trusted; no per-tab capability checks needed there.

### Evident gaps (ranked by severity as I see them) [I]
1. No network partitioning of cookies/HTTP cache/connection pool/auth (TODO at `http_loader.rs:2213`; key is URL only, `http_cache.rs:110`).
2. No storage partitioning (origin-only keys: `client_storage.rs:80`, `webstorage/mod.rs:72`, `indexeddb/mod.rs:70`).
3. Net/storage threads accept any request from any script thread; trust is by message content (origin passed in the message by script, e.g. `request.creation.init.origin`, `constellation.rs:2255`). A compromised script thread could claim another origin. [F] origin is a field of the request, not derived from the channel.
4. Event loop shared across origins of same eTLD+1 (by spec design).
5. Private mode unreachable (`is_private=false`, `constellation.rs:3688`).

## 3. Candidate boundaries to model/verify (ranked)

Rank = (isolation impact) x (tractability). LOC are whole files; the verified core would be smaller.

1. Event-loop assignment function (which pipeline gets which script thread/runtime). Property: two pipelines
   share an EventLoop only if same group and same eTLD+1 (or about:blank creator/parent), and never when sandboxed-origin.
   Code: `constellation/constellation.rs:893-1010` (~120 LOC) + `BrowsingContextGroup` (:254-290) + group creation (:3693) and opener (:4033-4113).
   Small, pure map logic. Best first target. Needs `registered_domain_name` (`servo_url`/`pub_domains`) as an axiom/model.
2. Storage key derivation + lookup (origin key, session key, private/public routing). Property: data written under key k is
   readable only via k; sessionStorage keyed by webview never crosses; private never touches public.
   Code: `storage/client_storage.rs` (195 LOC), `storage/storage_thread.rs` (83), webstorage in-memory map (~250 of its LOC).
   Also routing at `event_loop.rs:65-74` and `constellation.rs:2257-2266`. Small, and a natural spec for adding partitioning.
3. Net state routing and key functions: public vs private `HttpState` selection, cookie jar domain match, HTTP cache key,
   CORS cache partition key. Code: `net/cookie_storage.rs` (511), `net/http_cache.rs` key part (~40 of 1280),
   `net/fetch/cors_cache.rs` (230), `net/hsts.rs` (284). Property: with a partition key added, entries for key P are
   invisible to P'. Verifying the existing code shows the gap; verifying a fixed model proves the fix.
4. Constellation id-routing tables (`webviews`, `pipelines`, `browsing_contexts`; ownership of pipeline by webview):
   `constellation/constellation_webview.rs` (511) + `browsingcontext.rs` (214) + `session_history.rs` (277) +
   `pipeline.rs` (250). Property: every pipeline belongs to exactly one webview; messages for webview W never mutate W'.
   Medium size; invariant-style, good for model checking (TLA+/Alloy).
5. Channel-capability audit: which handles each script thread receives in `InitialScriptState` (`event_loop.rs:77-105`,
   ~30 LOC) and `InitialPipelineState`. Property: handles are only those allowed (public vs private, no other-tab senders).
   Tiny, but only verifies capability distribution, not message validation.
6. Message validation at the net/storage entry (does the server side check that the claimed origin matches the sender?).
   Currently it does not by construction (gap 3). Requires redesign (per-event-loop authenticated channel carrying an origin/partition),
   then a small model of that check. Highest payoff for single-process security; not verifiable as-is.
7. Not tractable for formal verification: SpiderMonkey compartments/GC, `script/dom` (huge, unsafe + generated bindings),
   webrender, GL drivers. Treat as trusted/axiomatic; only isolation by thread/runtime ownership (item 1) can be argued.

Suggested approach [I]: model items 1,2,3,4,6 as a small state machine (TLA+/Alloy or Rust+Kani/Creusot on extracted pure functions),
with the invariant "no cross-key read" on a unified key `(partition_site, origin, webview?, private)`.
