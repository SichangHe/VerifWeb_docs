# Difficulties of verifying real Rust web stacks and apps

(authored by agents unless marked 🧑)

Retrieved 2026-12-11. Tags: [PRIMARY] = quote taken from full text or page I downloaded (pdftotext, raw GitHub, RustSec files, APIs) or from a fetch-tool answer quoting the page. [SNIPPET] = seen only in a web-search result summary; wording unverified. "Not found" = searched, nothing located. Local copies: /tmp/vbdl/.

🧑 context: "Don't just say you think from memory... If we write a paper, things are trivial everywhere. Else, there might be parts that are not."

## Part A. How Rust backends are built

Fact (crates.io API, https://crates.io/api/v1/crates/NAME, 2026-12-11): total downloads / recent (90-day) downloads.
- serde 1,901,032,262 / 516,104,040
- serde_json 1,809,463,733 / 520,873,711
- tokio 1,328,800,324 / 368,560,472
- hyper 1,255,341,577 / 343,563,420
- tracing 1,175,855,458 / 334,831,301
- reqwest 1,026,461,491 / 316,556,184
- tower 948,827,491 / 293,231,493
- axum 666,814,182 / 200,809,312
- sqlx 214,922,702 / 69,944,767
- redis 144,845,852 / 42,912,517 (max version 2.0.0-rc.5)
- actix-web 95,549,526 / 14,769,551
- diesel 50,563,621 / 14,768,979
- sea-orm 31,813,994 / 6,995,730

Inference: downloads include transitive dependencies, so they measure ecosystem reach, not direct choices. Shape: tokio/hyper/tower underlie axum (about 14x actix-web in recent downloads); sqlx about 4.7x diesel.

Surveys:
- Rust Survey 2024, https://blog.rust-lang.org/2025/02/13/2024-State-Of-Rust-Survey-results/ [PRIMARY]: "Rust seems to be especially popular for creating server backends, web and networking services and cloud technologies." Also: "We have seen mentions of struggles with async programming (an all-time favourite)". No per-framework percentages in the text.
- JetBrains State of Rust 2025, https://blog.jetbrains.com/rust/2026/02/11/state-of-rust-2025/ [PRIMARY]: "Building web backends is the third most popular use case in the Developer Ecosystem 2025 survey." No axum/actix/tokio shares. Not found: per-framework numbers.
- Rust Survey 2025, https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results [PRIMARY]: "We landed long-awaited features in 2025 (let chains and async closures)". No framework shares.
- Lion paper (SOSP'26) [PRIMARY]: "Axum is one of the most popular Rust web frameworks".

## Part B. Candidate difficulties

### 1. Database concurrency / weak isolation

Practice evidence
- ACIDRain, SIGMOD 2017, https://www.bailis.org/papers/acidrain-sigmod2017.pdf [PRIMARY]: "These attacks are not theoretical: ACIDRain attacks have already occurred in a handful of applications in the wild, including one attack which bankrupted a popular Bitcoin exchange." And: "We apply a prototype 2AD analysis tool to 12 popular self-hosted eCommerce applications written in four languages and deployed on over 2M websites. We identify and verify 22 critical ACIDRain attacks".
- Feral Concurrency Control, SIGMOD 2015, https://www.bailis.org/papers/feral-sigmod2015.pdf [PRIMARY]: "feral invariants are the most popular means of ensuring integrity (and, by usage, are over 37 times more popular than transactions)"; "which—due to concurrency errors and lack of database support—may lead to data corruption (the remainder)".
- Ad hoc transactions, SIGMOD 2022, https://ipads.sjtu.edu.cn/_media/publications/concerto-sigmod22.pdf [PRIMARY]: "every studied application uses ad hoc transactions (up to 16 per application), 71 of which play critical roles"; "ad hoc transactions are error-prone—53 of them have correctness issues, and 33 of them are confirmed by developers".
- Elle (Jepsen), https://arxiv.org/abs/2003.10554 [SNIPPET]: "Elle revealed anomalies in every system we tested... Almost all of these anomalies were previously unknown."
- IsoDiff, VLDB 2020, https://dl.acm.org/doi/10.14778/3407790.3407860 [SNIPPET]: evaluated "on TPC-C and seven real applications under Snapshot Isolation and Read Committed".
- Augur, OOPSLA 2026, https://arxiv.org/pdf/2609.05288 [PRIMARY]: "The evaluation demonstrates that Augur finds feasible, unserializable executions in OLTP-Bench programs and in the widely used e-commerce application Spree."
- Rust-specific: Diesel maintainer weiznich, https://news.ycombinator.com/item?id=42287173 [PRIMARY via HN API]: "the async rust ecosystem is still in a place that makes it literally impossible to provide strong guarantees around handling transactions and make sure that they ended, which is a main reason why diesel-async is not considered stable from my side yet. This problem exists in all other async Rust database libraries as well, as it's an language level problem." (Links difficulty 1 to 2.)
- Caveat: all empirical studies target Ruby/Java/Python/PHP apps. No Rust (sqlx/diesel) incident study found.

Verification-state evidence
- Alone Together (Kaki et al., OOPSLA 2018), https://arxiv.org/pdf/1710.09844 [PRIMARY]: "Consequently, verifying high-level correctness properties in such environments remains a challenging problem." They give "a novel program logic" plus inference; "Case studies and experiments on real-world applications (written in an embedded DSL in OCaml)". The running example is TPC-C. So: logic exists, on a DSL, not on real ORM code.
- Gotsman et al., POPL 2016, https://dl.acm.org/doi/10.1145/2837614.2837625 [SNIPPET]: "the first proof rule for establishing that a particular choice of consistency guarantees for various operations on a replicated database is enough to ensure the preservation of a given data integrity invariant."
- Brutschy et al., POPL 2017, https://popl17.sigplan.org/details/POPL-2017-papers/50/ [SNIPPET]: dynamic serializability checking, evaluated on "debugging cloud-backed mobile applications and implementing clients of a popular eventually consistent key-value store".
- IsoPredict (PLDI 2024), https://arxiv.org/pdf/2404.04621 [PRIMARY]: "the first dynamic predictive analysis for data store applications under weak isolation levels"; "An evaluation on four transactional data store benchmarks".
- Bouajjani/Enea/Román-Calvo, https://arxiv.org/pdf/2303.12606 [PRIMARY]: "stateless model checking algorithms"; "implementation of these algorithms in the context of Java Pathfinder".
- Database side, Mathiasen/Timany/Birkedal, https://arxiv.org/pdf/2607.15877 [PRIMARY]: "But until now, there exists no method for formally verifying that a database implementation actually implements the isolation level that database vendors says it provides."
- Not found: verification of app invariants under SI/RC for Rust code, or for sqlx/diesel code.

### 2. Async cancellation (and liveness) in Rust

Practice evidence
- Oxide RFD 397, https://rfd.shared.oxide.computer/rfd/0397 [PRIMARY via fetch tool, short quotes]: "We've hit such issues several times now: omicron#3098, omicron#3351, omicron#1714, omicron#3356." Also: "We don't have an approach, methods, tools, etc." for ensuring new code is cancellation-safe.
- Oxide RFD 400, https://rfd.shared.oxide.computer/rfd/0400 [PRIMARY]: "we've found that one of the bigger practical issues has been async cancel correctness: the relatively unpredictable way an async Rust system can behave if futures are dropped".
- Futurelock, RFD 609, https://rfd.shared.oxide.computer/rfd/0609 [PRIMARY via fetch tool]: "Oxide initially saw this problem in oxidecomputer/omicron#9259."; "Since authorization uses the database, essentially every incoming HTTP request hung indefiniteily."; "a subtle, non-locally-reasonable, undebuggable problem to worry about that the compiler can't really help with". No formal tool proposed; only clippy-lint ideas.
- Rain's post, https://sunshowers.io/posts/cancelling-async-rust/ [PRIMARY]: "at Oxide we had a pretty bad bug around this: we had code to stop a bunch of services, all expressed as futures. We used try_join".
- Tokio docs, https://docs.rs/tokio/latest/tokio/macro.select.html [PRIMARY via fetch tool]: "The following methods are not cancellation safe and can lead to loss of data:" read_exact, read_to_end, read_to_string, write_all; Mutex::lock, RwLock::read/write, Semaphore::acquire lose queue position.
- Tokio liveness bugs (Lion §2.2) [PRIMARY]: "Issue 5020 is a Tokio bug in which a spawned task never completes"; "The issue remained open for over a year, and its fix required 18 commits and 38 review comments over 26 days"; "Tokio has 9 more confirmed liveness bugs similar to these two."

Verification-state evidence
- Lion, SOSP'26, https://dl.acm.org/doi/10.1145/3830418.3843879 (PDF https://coladog.github.io/assets/lion-sosp26.pdf) [PRIMARY]: "We demonstrate this framework via Lion, a Tokio-compatible runtime in Rust verified using Verus." But: "Lion's verified core is single-threaded: one executor, one reactor, and one event loop per thread." And: "Extending the verification to cover cross-thread work-stealing, where tasks migrate between cores and shared queues require concurrent reasoning, is a challenging direction for future work." And: "The guarantee is that the runtime never drops a task, not that the application makes progress: whole-application liveness is out of scope. Whether a task completes depends on user logic; task abort mid-wait is unmodeled." Cost: "The specification and proof burden is 39.6k lines, roughly 11.7× the verified executable code."
- Jackdaw, ESOP'27, https://arxiv.org/abs/2610.09198 (PDF text) [PRIMARY]: "Cancellation and task drop. Async tasks can typically be cancelled at any await point, at which time any wakers the task has registered with reactors must be reclaimed. Our model currently has no notion of obligation revocation". "Real-world async runtime implementations such as tokio use weaker atomic memory accesses for high performance; so far, we have not seen examples in which extra observable behaviors could result, but our technique is not checking this formally". "Our model cannot handle tokio's fairness mechanism, which requires pollables to cooperatively yield." "Known gaps in the existing model of LART include: a wake-one primitive (non-deterministically discharge one obligation in a repository) for single-permit synchronization idioms (e.g., tokio's Mutex, Semaphore)". Mutex/Semaphore are the primitives behind futurelock and cancel-unsafe waits.
- Takeaway: both verify the runtime's progress obligation. Neither checks user-level cancel safety or futurelock. Not found: verified cancel-safety checking of application code.

### 3. Generic / trait-heavy / async code in verifiers

- Kani, https://model-checking.github.io/kani/rust-feature-support.html [PRIMARY]: row "Await expressions No See Notes - Concurrency"; "Concurrent features are currently out of scope for Kani. In general, the verification of concurrent programs continues to be an open research problem where most tools that analyze concurrent code lack support for other features." Soundness page, https://model-checking.github.io/kani/soundness.html: "Kani verifies sequential code only. Concurrent programs are not supported."
- Creusot, https://raw.githubusercontent.com/creusot-rs/creusot/master/CHANGELOG.md [PRIMARY]: "Async code is currently unsupported by Creusot, we do not support generators or coroutines in our encoding."; "We do not currently support trait object reasoning. Like with raw pointers we generate verification conditions which are useless for anything beyond the most trivial checks."; "Creusot supports most closures in Rust, including FnOnce, FnMut or Fn, and we also support move closures."
- Aeneas, https://github.com/AeneasVerif/aeneas README [PRIMARY]: "The following limitations will be lifted by the ongoing work on separation logic: - unsafe code - concurrency". Third-party test (kerryhatcher/rusty-dev #88) reports "Dynamic trait method calls are not supported yet." [SNIPPET]. README on trait objects: not found.
- Prusti, https://viperproject.github.io/prusti-dev/user-guide/verify/closure.html [SNIPPET; my direct fetch of that URL was a 404]: closures "not yet supported"; issue #1431: closure features "still put on hold". Prusti on async or dyn: not found.
- Verus: async has partial support. PR #1839 body [PRIMARY]: "Here's a draft on how we plan to support `Async` functions." (PR closed, not merged.) Issue #3439, created 2026-11-05, now closed [PRIMARY]: "An `async fn` with an `ensures` clause cannot be called from a non-async function in another module when that module contains no local async function." Issue #2541 [SNIPPET]: trait method returning `impl Future + Send` implemented by an async fn hits an internal error. NeXosim PR #184 [SNIPPET, paraphrase]: Verus can verify async fn bodies and .await but not a custom executor, wakers or Pin-based polling.
- Takeaway: for a web handler (async fn + closures + tower middleware + dyn), Kani, Creusot and Aeneas reject async; Verus is early. Strongest "not trivial" signal, but partly tool engineering, not a research gap.

### 4. Macros / generated code

- Practice: serde and sqlx macros are ubiquitous (serde 1.9B downloads, sqlx 215M). Practice evidence that macro-generated code causes bugs in verified code: not found.
- Verus issue #3154, opened 2026-10-12, open [PRIMARY]: "An item that a macro call inside verus! produces is ignored, and nothing says so". Body: "it is not verified, and there is no warning."
- Verus issue #3178, opened 2026-10-14, open [PRIMARY]: "Verus checks hand-written trait impls against their trait specifications and type invariants, but trusts derived impls and anything marked `#[automatically_derived]`".
- Verus discussion #1987 [SNIPPET]: lists "verification of code generated by derive macros (for example, derive(Serialize) for serde)" as a future checking level.
- Not found: any paper verifying serde derive output or sqlx query! expansion.

### 5. Unsafe / lock-free internals

Practice evidence (RustSec, https://github.com/rustsec/advisory-db/tree/main/crates, raw files [PRIMARY])
- tokio RUSTSEC-2021-0124: "Data race when sending and receiving after closing a `oneshot` channel"; "This has been observed to cause memory corruption."
- tokio RUSTSEC-2021-0072: "Task dropped in wrong thread when aborting `LocalSet` task".
- tokio RUSTSEC-2025-0023: "Broadcast channel calls clone in parallel, but does not require `Sync`".
- tokio RUSTSEC-2026-0384: "On the multi-threaded runtime, there is a race condition between `Interval::poll_tick` and the runtime's time driver."; "This causes a data race and use-after-free on the timer's waker and task state in safe Rust"; "Since this issue is known to lead to crashes in production systems, the v1.54.0 release of Tokio has been yanked." (A regression from a PR, so churn reintroduces bugs.)
- tokio RUSTSEC-2026-0386: "`AsyncFd::new` and related constructors violate I/O safety".
- bytes RUSTSEC-2026-0007: "Integer overflow in `BytesMut::reserve`"; "may create out-of-bounds slices, leading to UB."
- hyper RUSTSEC-2022-0022: "Parser creates invalid uninitialized value"; RUSTSEC-2021-0020: "Multiple Transfer-Encoding headers misinterprets request payload" ("request smuggling").
- h2 RUSTSEC-2024-0003, 2023-0034, 2026-0258: DoS by resource exhaustion (logic bugs, not memory unsafety).
- Tokio blog, https://tokio.rs/blog/2019-10-scheduler [PRIMARY]: "loom has been an invaluable tool to use while working on the new scheduler. It caught more than 10 bugs that were missed by the other unit tests, hand testing, and stress testing."

Verification-state evidence
- RefinedRust, PLDI'24, https://dl.acm.org/doi/10.1145/3656422 [SNIPPET]: "a refinement type system—proven sound in the Coq proof assistant—with the goal of establishing foundational semi-automated functional correctness verification of both safe and unsafe Rust code"; evaluated on "a variant of Rust's Vec implementation". Not tokio/bytes.
- VerusBelt, PLDI'26, https://iris-project.org/pdfs/2026-pldi-verusbelt.pdf [PRIMARY]: "λVerus supports atomics with “sequentially consistent” ordering (SeqCst), together with non-atomic ordering".
- Verifying the Rust Standard Library, https://arxiv.org/pdf/2606.17374 [PRIMARY]: "the core difficulty for the standard library is specifying and verifying lock-free data structures under relaxed memory". "Tools such as VeriFast [25], Verus [31], and Gillian-Rust [4] target multi-threaded Rust, but applying their concurrency reasoning to the standard library’s lock-free types is future work."
- Not found: a proof of any tokio/bytes/hyper/h2 internal component. (Lion reimplements a Tokio-compatible runtime rather than verifying Tokio.)

### 6. Lack of specs for real web apps

- General spec problem: Ammons/Bodík/Larus, "Mining Specifications", POPL 2002, https://dl.acm.org/doi/10.1145/503272.503275 [SNIPPET]: "the need to formally describe correct behavior or errors is a major barrier to the widespread adoption of program verification".
- Rubicon (FSE'12), https://groups.csail.mit.edu/sdg/pubs/2012/rubicon-fse12.pdf [PRIMARY]: "All of these techniques require the programmer to build a separate model of their web application's behavior, and limitations of the modeling technique used mean the set of properties that can be checked is also limited. Rubicon, in contrast, is capable of checking any property expressible in first-order logic." Specs are hand-written in an RSpec-based DSL.
- Indirect: Feral paper shows invariants live in ORM validations, a de facto spec source. Not found: a study measuring how many web apps have written specs.
- Not found: spec inference/mining for web backends or REST handlers. Search returned only RestAssured (conformance to a given OpenAPI spec), https://shuye.dev/papers/RESTAssured-thesis.pdf [SNIPPET].

### 7. Multi-instance / distributed concerns

Practice evidence
- AWS DynamoDB disruption, Oct 2025, https://aws.amazon.com/message/101925/ [PRIMARY]: "The root cause of this issue was a latent race condition in the DynamoDB DNS management system that resulted in an incorrect empty DNS record for the service's regional endpoint ( dynamodb.us-east-1.amazonaws.com ) that the automation failed to repair." Two independent actors race on shared state.
- App-level idempotency/retry/cache incident studies: not found.

Verification-state evidence
- Grove, SOSP'23, https://arxiv.org/pdf/2309.03046 [PRIMARY]: "Because of retries, it is possible for a single clerk.Apply() call to result in an operation being applied more than once. A higher-level library handles deduplicating operations". Grove targets Go, Iris; vKV store.
- Anvil, OSDI'24, https://www.usenix.org/system/files/osdi24-sun-xudong.pdf [PRIMARY]: "We implemented Anvil for verifying Kubernetes controllers on top of Verus [61], an SMT-based deductive verification tool for Rust." and "Verus does not support temporal logic reasoning". Assumption: "an arbitrary number of faults can happen, but eventually faults stop happening".
- IronFleet, Verdi: not fetched; no quotes; unchecked.
- Takeaway: protocols and controllers are verified; request-level idempotency and cache coherence in typical web apps: not found.

### 8. Proof maintenance under churn

- seL4, https://sel4.systems/Research/pdfs/comprehensive-formal-verification-os-microkernel.pdf [PRIMARY]: "While the effort of the whole seL4 microkernel development, including design, documentation, coding, and testing, was 2.2 person-years (py), the total effort of the seL4 correctness proof was about 20 py". On change: "It modified about 12% of existing Haskell code, added another 37%, and reverification cost about 32% of the time previously invested in verification." Local changes: "the effort for reverification was always low and roughly proportional to the size of the".
- Lion [PRIMARY]: "The specification and proof burden is 39.6k lines, roughly 11.7× the verified executable code."
- SMT instability, Mariposa (FMCAD'23), http://www.contrib.andrew.cmu.edu/~bparno/papers/mariposa.pdf [SNIPPET]: "semantically irrelevant changes to the query can have large effects on the SMT solver's response"; 2.6% of 17,043 queries unstable. Verus: "1% of SMT queries from Verus verification projects are unstable" [SNIPPET].
- Web-stack churn (framework/dependency bumps) vs proofs: not found.

## Part C. Prior attempts on existing real web apps / stacks

- Verified HTTP KV server (DeepSpec), ITP 2021, https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ITP.2021.32 [PRIMARY PDF]: "The main challenges in developing the new KVServer stem from the significant increase in feature complexity across all levels of the server." Limitation: "we do not provide a full refinement proof connecting the implementation to a high-level “linear specification” that models the server’s behavior at the level of whole HTTP requests". New C code, not an existing server.
- Rubicon (FSE'12): bounded verification of Rails apps; five open-source apps [SNIPPET for count]; hand-written specs; Rails only.
- UrFlow (OSDI'10), https://www.usenix.org/legacy/events/osdi10/tech/full_papers/Chlipala.pdf [SNIPPET]: "We present a system for sound static checking of security policies for database-backed Web applications." For apps written in Ur/Web, not existing stacks.
- Bug finding (not verification) on existing apps: ACIDRain (12 e-commerce apps), Augur (Spree), IsoDiff (seven apps), ad hoc transactions (8 apps).
- LibSignal*/WHACL* (IEEE S&P 2019) [SNIPPET]: verified part inside a larger unverified app; "we do not implement a verified WhisperMessage parser, which would be significantly more complex."
- Not found: end-to-end verification of an existing real web app on an existing stack, any language. Not found: a report naming "the hardest part" of such an effort. ShardStore (S3) not fetched; unchecked.

## Verdict per difficulty

1. Weak isolation: practice evidence: strong (ACIDRain, Feral, ad hoc txns; all non-Rust); verified-already: partial (logics/checkers for DSLs, Java, Ruby traces; none for Rust/sqlx/diesel); research-worthy: likely. Key: https://www.bailis.org/papers/acidrain-sigmod2017.pdf, https://arxiv.org/pdf/1710.09844.
2. Async cancellation: practice evidence: strong (Oxide RFD 397/400/609, hung HTTP requests); verified-already: partial (runtime liveness only; cancellation and work-stealing unmodeled; user-level cancel safety not found); research-worthy: likely. Key: https://rfd.shared.oxide.computer/rfd/0609, Lion/Jackdaw quotes.
3. Generic/async/dyn code in verifiers: practice evidence: strong that web stacks use them (tokio/tower/axum downloads), but no study of verifier failures on web code; verified-already: no (Kani, Creusot, Aeneas reject async; Verus partial); research-worthy: likely, partly engineering. Key: https://raw.githubusercontent.com/creusot-rs/creusot/master/CHANGELOG.md.
4. Macros/generated code: practice evidence: weak (ubiquity only, no bug study); verified-already: no (Verus trusts/ignores derived impls); research-worthy: unclear (likely engineering). Key: https://github.com/verus-lang/verus/issues/3178.
5. Unsafe/lock-free internals: practice evidence: strong (RustSec: tokio, bytes, hyper, h2; Interval use-after-free 2026); verified-already: partial (SeqCst-only in VerusBelt; relaxed-memory std-lib proofs "future work"; no tokio component proof); research-worthy: likely for relaxed-memory library proofs, but that is library verification, not web-app verification. Key: https://github.com/rustsec/advisory-db/blob/main/crates/tokio/RUSTSEC-2026-0384.md, https://arxiv.org/pdf/2606.17374.
6. Missing specs: practice evidence: none found; verified-already: no (web-backend spec mining not found); research-worthy: unclear. Key: https://groups.csail.mit.edu/sdg/pubs/2012/rubicon-fse12.pdf.
7. Multi-instance/idempotency/caches: practice evidence: strong for infrastructure (AWS Oct 2025), weak for app-level idempotency; verified-already: partial (Grove exactly-once, Anvil controllers; not app handlers); research-worthy: unclear. Key: https://arxiv.org/pdf/2309.03046.
8. Proof maintenance: practice evidence: weak for web code, moderate generally (seL4 32% reverification for one feature; Lion 11.7x proof/code); verified-already: partial (no web-stack study); research-worthy: unclear (a cost argument, not a new problem). Key: https://sel4.systems/Research/pdfs/comprehensive-formal-verification-os-microkernel.pdf.

Caveats
- Search-result summaries were model-written and may paraphrase; re-check every [SNIPPET] before citing in a paper.
- Several 2026 sources (Lion, Jackdaw, Augur, std-lib paper, VerusBelt, Verus issues) are very recent and may change.
