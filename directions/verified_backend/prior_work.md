# Prior work: verified web backend stack

(authored by agents unless marked 🧑)

Provenance caveat. All pages were read through WebSearch/WebFetch, which returns a model-written summary of the page, not raw text. Quotes in double quotes are what that tool relayed as page text. I did not see raw pages. PDFs for Lion, VeriBetrKV and EverParse were unreadable (compressed), so those entries rest on search snippets or secondary pages (marked SNIPPET). Several sources (Lion, Jackdaw, verilith, vapache) are dated 2026 and are new to me. I could not cross-check them independently. Treat their claims as unreplicated.

Legend: REAL = verifies the deployable code itself. MODEL = verifies a model or spec only. LIB = reusable as a library today.

## 1. Async runtime

### Lion (SOSP '26)
- Citation: Zhou, Zhang, Chowdhury, Mu. "Lion: Modular Verification of Async Runtime Liveness." SOSP 2026. https://dl.acm.org/doi/10.1145/3830418.3843879 , code https://github.com/stonysystems/lion , artifact https://zenodo.org/records/22061599
- Quote (README): "A formally verified async runtime (experimental) that delivers performance and APIs comparable to those of unverified runtimes" and "Lion is an experimental asynchronous runtime verified with Verus".
- Search summary (SNIPPET, not a quote from the paper): the paper proves that every task the executor accepts is eventually polled. It does not verify the pollables that user code awaits. Executable code is 5.9k LOC, of which 3.4k is verified. The paper reports at least 95% of unverified-runtime throughput on nine workloads.
- Tool: Rust + Verus. REAL (runs on real I/O). LIB: partial. The README says "similar to Tokio", not drop-in. The published system is on branch `SOSP26AE`. The TCB is in `TCB_and_limitations.md`, which I did not read.

### Jackdaw: "Modular Responsiveness Verification of Rust Async Runtimes"
- Citation: Li, Beschastnikh, Summers. arXiv 2610.09198, to appear ESOP 2027. https://arxiv.org/abs/2610.09198
- Quotes: async runtimes "are critical infrastructure, yet verifying them has received little attention." Users care that "tasks submitted to the runtime eventually make progress." It introduces "a lightweight and modular proof technique".
- Tool: static analyses for Rust applied to existing runtimes (search snippet names smol and tokio). Checks existing code, not a rewrite. Not a Verus proof. LIB: analysis tool, not a runtime.

### Other
- verilith-sync (https://docs.rs/verilith-sync/latest/verilith_sync/): SPSC/MPMC queues, channels, mutex, RwLock in Verus (SNIPPET).
- No Kani, Creusot or Aeneas async executor found.
- Iris workshop 2026 talk "Extending Verus with Logical Atomicity" (SNIPPET only).

## 2. TCP / network I/O / TLS

### TCP
- Cluzel et al. "Layered Formal Verification of a TCP Stack." SecDev 2021. https://ieeexplore.ieee.org/document/9652642/
- Quote (search summary): "The translated code has been proven to be free of run-time errors and to respect the transitions of the TCP state machine, specified in RFC 793."
- SPARK/Ada on CycloneTCP (C). Partial and REAL. Not Rust.
- Sewell et al. "Engineering with logic" (J. ACM 66(1), 2018). HOL4 spec of TCP and sockets used as a test oracle. MODEL. SNIPPET.
- "Formal-TCPIP" (github.com/briliant-ben/Formal-TCPIP) is a self-described AI-generated Lean project. Claims unvetted. SNIPPET.
- No verified Rust TCP stack found.

### TLS and crypto
- Project Everest (F*/Low*): miTLS, HACL*, EverCrypt, EverParse. Retrospective: "Project Everest: Perspectives from Developing Industrial-Grade High-Assurance Software." https://dx.doi.org/10.1145/3805702 , https://project-everest.github.io/
  - Quote: "The properties verified in HACL* includes memory safety, freedom from several side-channel attacks, and functional correctness of each cryptographic primitive." Used in Firefox and Tezos (as relayed).
  - miTLS is called "partially verified" on the project site. Output is C. REAL for HACL*/EverCrypt. LIB from C or Rust bindings.
- Bert13/Bertie: Bhargavan, Kiefer, Schneider-Bensch, Hansen. "Formal Security and Functional Verification of Cryptographic Protocol Implementations in Rust." ePrint 2025/980, ACM CCS 2025 (https://dl.acm.org/doi/10.1145/3719027.3765213). Code https://github.com/cryspen/bertie
  - Quotes: "a portable, post-quantum implementation of TLS 1.3 written in Rust" and "the first security verification result for a protocol implementation written in Rust".
  - hax + F*/ProVerif/SSProve; crypto from libcrux. REAL Rust. LIB: yes, but a minimal TLS 1.3 (~7k LOC) and research-grade. Not an rustls replacement.
- Verdict: X.509 validation in Rust/Verus, USENIX Sec '25. https://github.com/secure-foundations/verdict . Search quote: "implemented in performant Rust code and verified using Verus". SNIPPET.
- rustls itself: no formal verification found. Only Kani proofs on glue in unrelated projects (SNIPPET).
- verilith-server uses aws-lc crypto and marks it trusted (see §3).

## 3. HTTP/1.1, HTTP/2, servers, parsing

### verilith-server and verilith-http (Verus). Newest and closest to the idea.
- https://docs.rs/verilith-server/latest/verilith_server/ (v0.1.0; anonymous; "The API will change.") and https://docs.rs/verilith-http/latest/verilith_http/
- Quote: "A formally verified (Verus) HTTP server built from the Verilith parsers", "aiming for nginx- and h2o-class speed."
- Quotes on what is proved: "Requests are exactly the specification's, in order.", "Request smuggling and desynchronization within a connection are ruled out by the theorem.", "Responses go out once each, in request order.", "Static files never leave the root", "No panics, overflow or out-of-bounds access in the above." Also "315 verified, 0 errors." The HTTP/2 core covers a flood budget for Rapid Reset (CVE-2023-44487).
- Trusted or unproven: "The event loop and OS shim are 'trusted, as in every server'." Crypto (aws-lc), HTTP/2 and HTTP/3 glue, QUIC connection, and file serving are plain Rust and only tested.
- REAL, partial. LIB: crates on docs.rs, but unstable and I could not identify authors. No third-party validation found. Very recent.

### vapache / httpd-rs (JD-P)
- https://github.com/JD-P/vapache
- Quote: "memory-safe, (partially) formally verified, drop-in-compatible Apache HTTP Server replacement written in Rust." Author: "full formal verification wasn't really practical with my token budget or necessary."
- Only security kernels (URI decoding, path canonicalization, HTTP/1.1 head parser) are in Verus. Partly AI-generated, with no adversarial pass. REAL, partial. Not a library.

### vhttp (TSVRN9): HTTP/3 from scratch in Verus (SNIPPET). Experiment.

### h5i-app-h1: no_std HTTP/1.1 in Rust with the core translated to Lean 4 via Aeneas (Medium post, SNIPPET). https://medium.com/@Koukyosyumei/i-built-a-tiny-http-server-in-rust-and-formally-verified-it-with-lean-4-ad8dd553bfbb

### DeepSpec networked server (Coq/VST/CertiKOS)
- Koh et al. "From C to Interaction Trees: Specifying, Verifying, and Testing a Networked Server." CPP 2019. https://arxiv.org/abs/1811.11911
  - Quote: "We present the first formal verification of a networked server implemented in C." Uses "Coq, VST, and QuickChick", with the OS axiomatized via CertiKOS. A swap server, not HTTP.
- Zhang et al. "Verifying an HTTP Key-Value Server with Interaction Trees and VST." ITP 2021. https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ITP.2021.32
  - Quotes: "We present a networked key-value server, implemented in C and formally verified in Coq." and "The server interacts with clients using a subset of the HTTP/1.1 protocol". Code at https://zenodo.org/record/4697379.
  - REAL C code. Subset of HTTP/1.1. LIB: no, but the "reusable and fully verified C string library" is one.

### Binary parsers and serializers
- Vest: Cai et al. "Vest: Verified, Secure, High-Performance Parsing and Serialization for Rust." USENIX Security 2025. https://www.usenix.org/conference/usenixsecurity25/presentation/cai-yi , https://github.com/secure-foundations/vest
  - Quote (README): "a framework based on Verus for building verified, secure, and performant parsers and serializers for binary data formats". Generated code is "provably memory-safe, arithmetically safe, panic-free, and terminating when their API preconditions hold". Limits: "The DSL and ASN.1 frontend are not by themselves verified and could contain bugs." Each release pins a Verus version.
  - Case studies: Bitcoin, TLS 1.3 handshake, WebAssembly (SNIPPET). Binary formats, not text HTTP. REAL Rust. LIB: yes (`vest_lib`).
- OwlC (USENIX Sec '25): protocol compiler producing Verus-verified libraries, built on Vest (SNIPPET).
- EverParse: Ramananandro et al. USENIX Security 2019. https://www.usenix.org/system/files/sec19-ramananandro_0.pdf . Search summary: "automatically generates efficient, low-level parsers and serializers in C from declarative descriptions of tag-length-value (TLV) binary message formats". The PDF was unreadable. This is a paraphrase from a search summary, not a quote from the abstract. EverParse3D (PLDI 2022) extends it. REAL C output. LIB: yes.
- Narcissus (Coq; Delaware et al., PLDI 2019): only seen via other papers (SNIPPET). Vest paper, as relayed: Narcissus "only prove non-ambiguity". Functional-style code, not zero-copy.
- Lean 4 MQTT parser (SBLP 2026) and "Access Control as Verified Parse Constraints" (arXiv 2609.12488): titles only (SNIPPET).
- Not found: verified HPACK, or verified HTTP in Dafny or Isabelle.

## 4. Routing, request validation, JSON/serde

- Nothing found for verified JSON or serde-like serialization in Rust. A search returned only LLM-vericoding benchmarks.
- The Dafny standard library is reported to contain a JSON module. That is from the search tool's memory and I did not verify it.
- verilith-server has request-field validation for HTTP/2 only.
- Routing frameworks: no verified Rust router found.
- Closest: Vest (binary), Narcissus (Coq encoders), Storm (policy checks, §6).

## 5. Databases and storage

- CapybaraKV (Verus) and CapybaraNS (Dafny). LeBlanc et al. "PoWER Never Corrupts: Tool-Agnostic Verification of Crash Consistency and Corruption Detection." OSDI 2025. https://www.usenix.org/system/files/osdi25-leblanc.pdf , https://github.com/microsoft/verified-storage
  - Quote (README): "This repository contains code for verified storage systems." Components: pmemlog, multilog, capybaraKV: "A persistent-memory key-value store that handles both crash consistency and bit corruption."
  - Search summary (SNIPPET): "first verified PM KV store". MIT-licensed. Targets persistent memory, not SSD or WAL files. REAL. LIB: research code, no stable API.
- Hance et al. "Storage Systems are Distributed Systems (So Verify Them That Way!)." OSDI 2020. https://www.usenix.org/system/files/osdi20-hance.pdf . VeriBetrKV, a Bε-tree KV store in Dafny compiled to C++ (SNIPPET, PDF unreadable). REAL. Not Rust.
- verified-ironkv (https://github.com/verus-lang/verified-ironkv): a Verus port of IronFleet's IronKV. Quote (Verus site): "uses distribution for improved throughput by moving 'hot' keys to dedicated machines." Distributed KV, not SQL.
- Malecha et al. "Toward a Verified Relational Database Management System." POPL 2010. https://dl.acm.org/doi/10.1145/1706299.1706329 . Quote: "The functional specification of RDBMS behavior, RDBMS implementation, and proof that the implementation meets the specification are all written and verified in Coq." Coq/Ynot, in-memory. REAL (extracted). Old, not LIB.
- DBCert (arXiv 2203.08941): verified SQL to imperative compiler in Coq. The SQL parser and JS runtime are unverified. Q*cert (Coq). SNIPPET.
- SQLeanite (Lean; github.com/adamritter/sqleanite): B+ tree, SQLite codecs, WAL, rollback journal. Recent and unvetted. SNIPPET.
- FSCQ, Cosette and CertiSQL: I did not find their pages this session. No claims made.
- No verified Rust SQL client, driver or connection pool found.

## 6. Framework-level and web-app verification

### Anvil (what the human mentioned)
- Sun, Ma, Gu, Ma, Chajed, Howell, Lattuada, Padon, Suresh, Szekeres, Xu. "Anvil: Verifying Liveness of Cluster Management Controllers." OSDI 2024 (Jay Lepreau Best Paper). https://www.usenix.org/conference/osdi24/presentation/sun-xudong , https://github.com/vmware-research/verifiable-controllers
- Quote (README): "Anvil is an experimental framework to build practical, formally verified, cluster management controllers."
- Quote (USENIX abstract, as relayed): "a general specification we call eventually stable reconciliation, written as a concise temporal logic liveness property." It verified three Kubernetes controllers (ZooKeeper, RabbitMQ, FluentBit), "comparable in terms of features and performance to widely used unverified controllers".
- Developer-facing design (README as summarized by the fetch tool). The developer writes a `reconcile()` as a state machine via a `Reconciler` trait. It has an initial state and a `reconcile_core` transition. Each step returns a new state plus at most one request (Get/List/Create/Update/Delete). A shim layer performs the requests via the `kube` client. Specs and proofs are written in verus-tla (a TLA embedding in Verus), and the README warns proofs need "some expertise in SMT-based theorem proving." The proof is done once, generically: ESR holds for any reconciler satisfying the developer's per-controller spec, and Anvil's lemmas discharge the temporal reasoning. The README does not list the TCB. Inferred, not stated: shim, `kube`, Verus and the environment model.
- The "Welder"/CORE follow-on composes controllers. Not a packaged library: "download the source and import" (paraphrase of README).
- Takeaway for the idea: Anvil is a framework with one fixed top-level property (ESR) plus a shim. Verified web servers would need the analogous fixed property plus a verified I/O shim.

### Web frameworks
- Ur/Web: Chlipala, POPL 2015. https://dl.acm.org/doi/10.1145/2676726.2677004 . Quote (via search summary): "a domain-specific, statically typed functional programming language with a much simpler model for programming modern Web applications." Simplicity and static checks (UrFlow), not machine-checked proofs of the implementation. Real deployed language.
- Storm: Lehmann et al., OSDI 2021. https://www.usenix.org/system/files/osdi21-lehmann.pdf . Summary: refinement types enforce data-dependent policies at compile time, with "policies... under 70 LOC... under 1% of the application". Verifies app policy, not the server. Uses Liquid Haskell-style types.
- LWeb: Parker, Vazou, Hicks. POPL 2019. https://goto.ucsd.edu/~nvazou/lweb/POPL19.pdf . Summary: "marries the LIO Haskell IFC enforcement library with the Yesod web programming framework". Runtime IFC with proven guarantees about the library.
- Hails (Haskell, LIO, dynamic IFC), Jacqueline (Python/Django, faceted execution, arXiv 1507.03513): dynamic IFC, no implementation proof. SNIPPET.
- None verify the HTTP server or runtime beneath. They sit on top of an unverified stack.

## 7. Verus ecosystem

Source: https://verus-lang.github.io/verus/publications-and-projects/ (list as relayed by fetch tool).
- verified-ironkv, verified-memory-allocator (mimalloc-based), verified-node-replication, microsoft/verified-storage, verified-nrkernel, Asterinas vostd, rlsf-verified (TLSF allocator), verus-tla (TLA+ embedding from Anvil), blubber, verified-graphs.
- Papers with code: Atmosphere (SOSP 2025), Anvil, VeriSMo (OSDI 2024), PoWER, Vest, Verdict, OwlC, CortenMM (SOSP 2025).
- The tool reported: "The page has no entry for vstd and no entries specifically about async." The list was captured before Lion, verilith and Jackdaw.
- vostd (https://github.com/asterinas/vostd). Quote: "The `vostd` project provides a formally-verified version of OSTD, the (unofficial) standard library for OS development in safe Rust." Quote: "This work is ongoing". Focus: memory management and synchronization. Reports bugs found. A kernel library, not a web library.
- VerusBelt (PLDI 2026, https://iris-project.org/pdfs/2026-pldi-verusbelt.pdf): semantic foundation for Verus (SNIPPET).
- No Verus-verified std collections, `Vec`/`HashMap` ecosystem, or crates.io-style Verus package set found beyond vstd and these repos.

## 8. Properties usually claimed for verified servers

Each is tied to a source above.
- Memory and arithmetic safety, no panics: Vest ("memory-safe, arithmetically safe, panic-free, and terminating"), verilith-server ("No panics, overflow or out-of-bounds access in the above."), HACL* (memory safety, side-channel freedom, functional correctness).
- Functional correctness vs. spec/RFC: verilith-server (RFC 9112 §9.3 persistence, RFC 9113 flow control), DeepSpec ("one client at a time" spec vs. CompCert semantics of the C code), TCP/SPARK (RFC 793 transitions).
- Parser security: non-malleability and non-ambiguity (Vest, EverParse). Request smuggling and header-injection exclusion (verilith-server).
- Resource bounds / DoS: flood budget for Rapid Reset (verilith-server). "resource ledger" (vapache, weak, AI-written).
- Liveness / responsiveness: Lion (executor eventually polls accepted tasks), Jackdaw, Anvil ESR.
- Crash consistency and corruption detection: CapybaraKV.
- Information flow / policy: Storm, LWeb, Hails, Jacqueline, UrFlow (app layer, mostly unproved implementation).
- Path confinement: verilith-server ("Static files never leave the root"), relying on kernel openat2.
- Usual trust gaps: event loop and OS shim, crypto, glue code, spec fidelity. Lion README as relayed: liveness incidents found "outside the verified region". I did not verify this wording in the paper.

## gaps

Rust-specific. "Verified" means mechanically proven about the shipped code, and "reusable" means a published crate others can depend on.
- Async runtime: Lion exists (research, branch-based, not clearly a drop-in Tokio). Confidence 80% that nothing more mature exists.
- Verified reactor-to-user glue and pollables (what user futures do): no. The Lion paper says pollables are unverified. Confidence 75%.
- TCP stack in Rust: none found. Confidence 70%. Only SPARK on C.
- TLS in Rust: Bert13 and libcrux are verified but minimal. No verified rustls-class server TLS with certificate handling, ALPN, session resumption. Confidence 70%. Verdict covers X.509 only.
- HTTP/1.1 parser and server: only verilith-* and vapache, both from 2026, unvetted, with trusted event-loop shim. Confidence 60% that nothing mature or peer-reviewed exists. HTTP/2 HPACK and HTTP/3 are unverified glue even there.
- Router, request validation, JSON/serde: no verified reusable Rust implementation found. Confidence 75%. Weakest search coverage was here.
- SQL client / ORM / connection pool: none found. Confidence 80%.
- Embedded storage engine (SSD, WAL, B-tree) in Verus: only PM-specific CapybaraKV and IronKV. Confidence 65%. Verus VeriBetrKV port not found.
- End-to-end integration (verified runtime + server + TLS + DB behind one easy API with a single top-level theorem): none found. Confidence 85%. Anvil is the only framework-level design precedent, for controllers.
- Unsearched or unverified: FSCQ, Cosette/CertiSQL, Vigor, Ironclad/IronFleet pages, seL4 networking, Fiat Cryptography, Dafny JSON library, Aeneas/Charon-based Rust libraries, Prusti/Creusot HTTP crates.
