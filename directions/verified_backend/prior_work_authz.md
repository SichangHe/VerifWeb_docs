# Prior work: verified routing, validation, authorization

(authored by agents unless marked 🧑)

Date of search: 2026-12-10. Method: WebSearch + WebFetch, plus `pdftotext` on downloaded PDFs.

Evidence labels used below:
- [PDF] = I extracted the PDF text myself and copied the quote from it.
- [FETCH] = quote came back from WebFetch, whose small summarizer model may have trimmed or altered wording. Re-check before citing in a paper.
- [SNIPPET] = seen only in search-result text, never opened. Treat as unverified.

Bottom line: no work found that proves "route matches, then auth allows, then input satisfies schema, then handler runs" for Rust. Nearest items are a small Lean 4 hobby framework (leanweb), Cedar (authz only, model-vs-Rust by testing), and Storm (Haskell, authz types only). Novelty claim is plausible but must be scoped (see end).

## Ranking by closeness to the planned theorem

1. leanweb (Lean 4; router + guard + decoder + HTTP parse proofs)
2. Cedar (authorization semantics proved in Lean; Rust only tested against it)
3. Storm (Haskell/LiquidHaskell web framework, compile-time policy enforcement)
4. Verus HTTP-layer neighbours: ironhttp, vapache/httpd-rs, verilith-url, verilith-json, Vest
5. Sesame, LWeb, Blockaid, Verdict, "Access Control as Verified Parse Constraints"
6. Everything else (JSON Schema theory, C-to-Interaction-Trees, etc.)

## Top 3: what each does and does NOT cover

### 1. leanweb (closest)
- Source: https://github.com/VitorNathanG/leanweb (owner VitorNathanG; 1 star; no paper) [FETCH, README only]
- Tool/language: Lean 4; compiled to a real TCP server (libuv FFI).
- Quote [FETCH]: "A small Lean 4 web framework with a formally verified core and a real TCP server."
- Quote [FETCH]: "A selected handler belongs to a matching registered route" (`Router.lookup_sound`)
- Quote [FETCH]: "A denied policy returns rejection, not the downstream action" (`Middleware.guard_denied`)
- Quote [FETCH]: "Successful decoding establishes the declared source relation and constraints" (`Decoder.sound`)
- Quote [FETCH]: "Successful parsing is equivalent to the independent request specification" (`Wire.parse_iff_represents`)
- Real code vs model: real code (the proofs are about the program that runs), but trusted runtime: "The TCP FFI, libuv, OS, compiler, and Lean runtime remain outside the application proofs."
- Does NOT cover:
  - Not Rust, not Verus. Different ecosystem and proof style.
  - Policy content is opaque: "It does not prove that a policy correctly implements your security requirements."
  - Router: exact method/path only, "no parameters or wildcards" (from search snippet [SNIPPET]; README says exact matching); no URL normalization.
  - Query parsing regression-tested only: "The raw query binder's syntax and duplicate-key behavior are regression-tested, not proved."
  - Self-described: "This is a working foundation, not a production framework or a verified HTTP stack."
  - Unknown (not checked): whether the four lemmas are composed into ONE end-to-end theorem of our shape, or are separate lemmas. Read the repo before claiming we differ.
  - Maturity: single-author, unreviewed README claims.

### 2. AWS Cedar
- Papers:
  - Cutler, Disselkoen, Eline, He, Headley, Hicks, Hietala, Ioannidis, Kastner, Mamat, McAdams, McCutchen, Rungta, Torlak, Wells. "Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization." PACMPL 8(OOPSLA1):670-697, 2024. https://doi.org/10.1145/3649835 ; arXiv https://arxiv.org/abs/2403.04651
  - Disselkoen, Eline, He, Headley, Hicks, Hietala, Kastner, Mamat, McCutchen, Rungta, Shah, Torlak, Wells. "How We Built Cedar: A Verification-Guided Approach." FSE 2024 Industry, pp. 351-357. https://doi.org/10.1145/3663529.3663854 ; arXiv 2407.01688
- Tool/language: Lean 4 model + proofs; production code in Rust; SMT (cvc5) for analysis.
- Quote, OOPSLA [PDF]: "We have formalized Cedar in Lean [35] and used Lean's proof assistant to prove the properties mentioned above. We have implemented Cedar in Rust, and used extensive differential random testing to ensure that the implementation matches the model."
- Quote, OOPSLA [PDF]: "Since the authorizer is part of an application's security trusted computing base (TCB), we take extra steps to confirm its design and implementation are correct."
- Quote, OOPSLA [PDF]: "Forbid trumps permit: If any forbid policy evaluates to true, the request is denied." / "Default deny: If no permit policy evaluates to true, the request is denied." / "Explicit allow: If a request is allowed, some permit policy evaluated to true."
- Quote, FSE [PDF]: "Developing a system with VGD involves writing an executable formal model of the system and mechanically proving properties about the model; writing production code for the system in a traditional language; using differential random testing (DRT) to check that the production code matches the model; ..." (abstract wrapped in PDF text; first clause reconstructed from truncated columns, verify against PDF before quoting)
- Quote, FSE [PDF]: "we found and fixed 4 bugs in Cedar's policy validator" while proving, and "PBT helped us find and fix 21 additional bugs".
- Quote, FSE [PDF], why Rust is not proved: "Another approach would be to develop only in Rust and prove correctness of the Rust code directly, using a tool like Aeneas [19], Kani [23], Prusti [1], Creusot [12], or Verus [25]. The main challenge here is that tools for verifying Rust code are not (yet) up to the task, e.g., they cannot handle much of the standard library, ..."
- Quote, FSE [PDF]: "we randomly generate millions of inputs—access requests, entities, and policies—and send them to both the Lean model and the corresponding Rust production implementation."
- Properties proved on the Lean model (FSE list): forbid trumps permit; default deny; explicit allow; order independence; sound slicing; validation soundness; termination.
- Real code vs model: proofs are on a Lean MODEL. Rust is checked by differential random testing (evidence, not proof). Parser has no model (property-based tests only).
- Does NOT cover:
  - Rust enforcement code is unproved (tested against model).
  - No HTTP layer, no routing, no input/schema validation of request bodies. Cedar's input is an already-formed (principal, action, resource, context) request.
  - Mapping HTTP request -> Cedar request is the application's job and unverified.
  - Does not show the app actually calls the authorizer before running handler. This "enforcement point" gap is exactly where our theorem sits.
- Side note: search snippets mention an earlier Dafny effort ("Formally Verified Cloud-Scale Authorization", AWS) [SNIPPET, memory]. Grepping the FSE and OOPSLA text I downloaded found no "Dafny" string, so do not cite Dafny for Cedar without finding that source.

### 3. Storm (OSDI 2021)
- Citation: Lehmann, Kunkel, Brown, Yang, Vazou, Polikarpova, Stefan, Jhala. "Storm: Refinement Types for Secure Web Applications." OSDI 2021, pp. 441-459. https://www.usenix.org/conference/osdi21/presentation/lehmann
- Tool/language: Haskell, LiquidHaskell refinement types, Yesod-like MVC; LIO for the reference model.
- Quote [PDF]: "We present Storm, a web framework that allows developers to build MVC applications with compile-time enforcement of centrally specified data-dependent security policies."
- Quote [PDF]: "To evaluate the security guarantees of Storm, we build a formally verified reference implementation using the Labeled IO (LIO) IFC framework."
- Quote [PDF]: "...centralizing the trusted code to under 1% of the application, and statically enforces security with modest type annotation overhead, and no run-time cost."
- Real code vs model: real framework, type-checked; noninterference is established for a formal core (λStorm, "reference implementation") and linked to the framework via LiquidHaskell checks of the API; the app code is checked by types.
- Does NOT cover:
  - Haskell, not Rust; guarantee depends on LiquidHaskell's checker, GHC and the trusted ~1% code.
  - Policy is about data flow to users (IFC over DB rows), not "request is allowed to reach this handler".
  - No URL routing correctness, no URL normalization, no schema validation theorem, no HTTP parsing.
  - Not a single theorem "handler runs only if route matches AND auth allows AND input valid".

## Other relevant work, by question

### Q1 extras: Cedar-adjacent
- "Access Control as Verified Parse Constraints", Iammongkol, Huang, Eyers. arXiv 2609.12488 (submitted 11 Sep 2026). https://arxiv.org/abs/2609.12488 [FETCH]
  - Tool: EverParse (F*/Low*), C output, seL4 demo.
  - Quote [FETCH]: the validator "accepts if and only if the decision function accepts" for every policy, request, session (fetch summary, wording may be altered).
  - Gap vs us: C not Rust; policies from a fixed-offset, bounded class; abstract does not mention HTTP or routing; "faithful enforcement of a policy, not that the policy itself is secure".
- Verdict (X.509 validation, USENIX Security 2025, Verus) https://www.usenix.org/system/files/usenixsecurity25-lin-zhengyao.pdf [SNIPPET]
  - Snippet: "from user-defined policies, we automatically derive efficient Rust code with generated proofs of correctness in Verus." Pattern (policy DSL -> verified Rust) is the closest methodological precedent for us, but domain is certificate validation, not web.
- AWS patent "Verified access control policy compilation" [SNIPPET]; not a paper, skip.

### Q2: routers, path matching, URL normalization
- verilith-url (Rust + Verus), https://docs.rs/verilith-url/latest/verilith_url/ , v0.1.0, authors not named [FETCH]
  - Quote [FETCH]: "`api::parse` returns exactly the URL record that `spec::parse_url` returns"
  - Quote [FETCH]: "Every URL that is returned satisfies `Url::wf`"; "`cargo verus focus` reports 611 verified, 0 errors."
  - Not covered [FETCH]: getters, setters glue, C ABI, `origin` are unverified; no router or path matching ("The page doesn't mention a router").
  - Trusted base [FETCH]: "`spec.rs`", "Verus, Z3, rustc".
  - Relevance: a WHATWG URL parse/dot-segment spec we could reuse or cross-check instead of writing our own. Companion "vuri" (RFC 3986) is not public yet [SNIPPET].
- JD-P/vapache and httpd-rs, https://github.com/JD-P/vapache [SNIPPET + FETCH]
  - Snippet: "percent-decoding, URI path canonicalization, request-head parsing, body framing, HTTP/2 admission and rewrite target classification" in Verus; "194 verified functions, 0 errors".
  - Fetch of README says verification was only partial: "A memory-safe, (partially) formally verified, drop-in-compatible Apache HTTP Server replacement." Routing/ACL outcomes were tested against apache2 as oracle, not proved.
- peterk/ironhttp, https://github.com/peterk/ironhttp [FETCH]
  - Quote [FETCH]: protocol logic "is written in Rust and verified with Verus against a formal specification derived from RFC 9110 and RFC 9112."
  - Quote [FETCH]: "1183 verified items, 0 errors, and 0 `assume`/`external_body` escape hatches in the verified core."
  - Quote [FETCH]: "A thin, unverified tokio shell moves bytes between sockets." "Routing is static: each listener names exactly one upstream from the allowlist"
  - Gap: a proxy; no auth, no schema validation, no path-pattern router.
- JacobAsmuth/qed (Lean 4 frontend framework) https://github.com/JacobAsmuth/qed [SNIPPET]
  - Snippet: router round-trip law (route -> URL -> route); "The proof covers the links your app builds, not what someone types in the address bar". Client-side; not server routing.
- TSVRN9/vhttp (HTTP/3 in Verus), dkubb/verin (Verus refinement types incl. HTTP/HTTPS URL types) [SNIPPET only, not opened]
- No Coq/Lean/Isabelle/F* formalization of WHATWG URL found by search. (Absence of evidence from 1 query; did not search Isabelle AFP or Rocq packages directly.)
- Network "routers" papers (SCION, arXiv 2405.06074) are packet forwarding, unrelated [SNIPPET].

### Q3: reference monitors / access control in web apps
- Blockaid: Zhang, Sheng, Chang, Panda, Sagiv, Shenker. OSDI 2022. https://www.usenix.org/conference/osdi22/presentation/zhang ; arXiv 2205.06911 [SNIPPET]
  - Snippet: it "intercepts database queries from the application, attempts to verify that each query is policy-compliant, and blocks queries that are not", using SMT; policies are SQL views; evaluated on three Rails apps.
  - Gap: runtime SMT check on SQL, no proof of the checker's code, Ruby/Rails, no routing/validation.
- LWeb: Parker, Vazou, Hicks. POPL 2019. https://arxiv.org/abs/1901.07665 [SNIPPET]
  - Snippet: "used Liquid Haskell to prove termination-insensitive noninterference"; Yesod + LIO; "first metatheoretic proof carried out in Liquid Haskell". Gap: Haskell, IFC over DB, no routing/validation.
- Hails (Giffin et al.), Jeeves/Jacqueline (Yang et al.): dynamic IFC enforcement, no machine-checked proofs of the framework [SNIPPET; Lifty paper characterizes them]. Lifty: Polikarpova et al., ICFP 2020, arXiv 1607.03445 [SNIPPET].
- Sesame (SOSP 2024), Albab, Agvanian, Aby, Tiffany, Portland, Ridley, Schwarzkopf. https://cs.brown.edu/people/malte/pub/papers/2024-sosp-sesame.pdf
  - Quote [PDF]: "Sesame combines sandboxing and a novel static analysis to prevent privacy regions from leaking data. Sesame enforces a policy check before externalizing data, and it supports custom I/O via reviewed, signed code."
  - Quote [PDF]: "Sesame also relies on the soundness of the Rust type system, its compiler, and the correct implementation of Sesame components, all of which are trusted."
  - Gap: Rust, but no formal proof (type-system + static analysis + review); privacy of outputs, not routing/auth/validation.
- Not found / not checked in depth: Ur/Web UrFlow, Estrela, Scooter & Sidecar, Qapla, Multiverse DBs, Nemo/RubyX/Space, Cocoon, Carapace. I did not search these; no claims about them. Only Cedar's FSE text confirmed that no Rust prover (Aeneas/Kani/Prusti/Creusot/Verus) was used for Cedar.
- Searched "Verus/Prusti/Creusot/Kani web authorization": found no such project other than the Verus neighbours above (one search; not exhaustive). The `secure_authz` crate (axum/actix middleware) is unverified [SNIPPET].

### Q4: input validation / deserialization
- verilith-json (Rust + Verus) https://docs.rs/verilith-json/latest/verilith_json/ ; repo https://github.com/verilith/verilith [SNIPPET, not opened]
  - Snippet: "proven correct with Verus: exactly RFC 8259, no panics, bounded recursion"; "json 890 verified with 0 errors" (PR 216). SIMD kernels are `external_body` wrappers (trusted).
  - Gap: syntax parsing only; no schema or typed extraction.
- Vest: Cai, Singh, Lin, Bosamiya, Gancher, Surbatovich, Parno. USENIX Security 2025. https://www.usenix.org/system/files/usenixsecurity25-cai-yi.pdf ; repo https://github.com/secure-foundations/vest [SNIPPET]
  - Snippet: "the compiler itself is not verified; Verus verifies the generated code." Binary formats; combinators with spec-level `spec_parse`/`spec_serialize`. Closest Verus pattern for "typed extraction with a parse/serialize spec".
- EverParse (Ramananandro et al., USENIX Security 2019), F*/Low*, C output, binary formats [SNIPPET].
- JSON Schema theory (not machine-verified): Pezoa et al., "Foundations of JSON Schema," WWW 2016; Attouche et al., arXiv 2202.12849; "Validation of Modern JSON Schema: Formalization and Complexity," arXiv 2307.10034 (Scala validator tested on the suite, "not machine-verified" per snippet); Blaze, arXiv 2503.02770 (leaves verification as future work) [SNIPPET]. No Coq/Isabelle/Lean JSON Schema validator found.
- Narcissus (Coq, Delaware et al.) named in the Vest comparison [SNIPPET]; not opened.

### Q5: verified servers / frameworks end-to-end
- Koh, Li, Li, Xia, Beringer, Honoré, Mansky, Pierce, Zdancewic. "From C to Interaction Trees: Specifying, Verifying, and Testing a Networked Server." CPP 2019. https://arxiv.org/abs/1811.11911 [SNIPPET]
  - Quote [SNIPPET]: "We present the first formal verification of a networked server implemented in C." Coq, VST, QuickChick, CertiKOS axioms.
  - Gap: a "swap server", not HTTP routing/auth/validation; C.
- Follow-up "Verifying an HTTP key-value server with Interaction Trees and VST" [SNIPPET, name only; not opened].
- Ironclad Apps, IronFleet (Dafny) [SNIPPET, memory]: full-system/distributed verification; no web routing/auth/validation layer.
- Not searched: Fiat/Narcissus servers, Kami, Vigor. No claims.
- No end-to-end verified web framework in Rust found. leanweb (Lean) is the only item combining router + guard + decoder proofs.

## Suggested novelty scoping (inference, not fact)

Safe to claim (given what I found):
- Rust, proved in Verus, on the executable dispatch code (not a separate model).
- One composed theorem over route match + auth decision + schema-satisfying typed input, with handler unreachable otherwise.
- Link between an authorization policy semantics and the enforcement point in real code, which Cedar leaves to the application.

Do NOT claim:
- "first verified web router/validator/authz": leanweb already proves router, guard and decoder lemmas in Lean.
- "first verified URL parser in Rust/Verus": verilith-url exists.
- "first Verus HTTP parsing": ironhttp, vapache.

Open checks before writing the claim:
1. Read leanweb source: is there a single end-to-end theorem? Does the router support patterns?
2. Read the Verdict paper fully (policy DSL -> verified Rust is our method).
3. Search specifically: Ur/Web, Estrela, Scooter, Qapla, Cocoon, Carapace, Narcissus servers (not done here).
4. Confirm [FETCH] quotes against primary text (leanweb README, ironhttp README, verilith-url docs, 2609.12488).
