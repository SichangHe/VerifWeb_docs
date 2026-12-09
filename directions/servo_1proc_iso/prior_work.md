# Prior work for verifying single-process Servo tab isolation (new items only)

(authored by agents)

Scope: adds to vlm41_shareproc/{REPORT,formal,industry}.md and vlm9_shareproc/REPORT.md; none of those re-surveyed.
Labels: [F] = fact quoted from a fetched page or search-tool excerpt; [I] = my inference.
Caveat [F]: quotes marked (excerpt) came via the WebSearch tool's summary of the page, not my own read of the page. Two PDFs (Quark, IBOS) were unreadable to WebFetch, so no verbatim text from them beyond search excerpts.

## A. Servo's own process and isolation model

A1. Servo Book, Architecture (undated, current)
- link: https://book.servo.org/design-documentation/architecture.html
- [F] (excerpt) "When multiprocess mode is enabled, each script thread runs in its own web content process. When multiprocess mode is disabled, all script threads run in the embedder process."
- [F] (excerpt) "Similar to Chromium and WebKit2, we intend to have a trusted embedder process and multiple, less trusted web content processes."
- [F] (excerpt) one constellation per Servo instance "manages the web content processes for all frames in all WebViews".
- fit: defines the trust boundary we must preserve when collapsing to one process. Single-process mode = the existing "disabled" mode, so all isolation then rests on threads + Rust + SpiderMonkey realms. [I]

A2. servo-ohos issue #16, "Ipc-channel servo usage security review" (2026)
- link: https://github.com/openharmony-rs/servo-ohos/issues/16
- [F] "the net thread in the main process trusts every field a content process puts in a message."
- [F] "Nothing ties a message to the process that sent it."
- [F] "// XXXManishearth: Check origin against pipeline id (also ensure that the mode is allowed)."
- [F] "Opaque filtering happens only in the content process."
- [F] "Android, OHOS, servoshell and arkweb use ipc-channel's inprocess backend, so there is no process boundary to attack there."
- [F] fix proposed: "Bind a separate main-process resource endpoint to each event loop's site" (paraphrase by fetch tool).
- fit: the single most useful artifact. It lists the exact missing checks (origin/pipeline binding in net, resource, file-picker, cookies). In one process these become the ONLY isolation, so they are the first verification targets. Property: every request's origin/client/policy comes from trusted pipeline state, not from the message. [I]
- also [F] (excerpt): a compromised content process under -M "can therefore read or plant HttpOnly and Secure cookies for any site" (main process does not enforce site boundaries).

A3. servo/servo #48185, forkserver/zygote (2026)
- link: https://github.com/servo/servo/issues/48185
- [F] "When running in multiprocess mode, Servo currently does a fairly basic dance where each content process initializes fully."
- [F] "how does that interact with sandboxing? (which is currently not working in Servo, and gaol looks unmaintained)."
- fit: upstream admits sandbox is non-working; multiprocess is not a trusted baseline. Strengthens the case that a verified in-process design is not a downgrade. [I]

A4. Downstream sandbox status: hermes-browser #12, swervo PR #42
- links: https://github.com/KaykCaputo/hermes-browser/issues/12 ; https://github.com/airgap/swervo/pull/42
- [F] (excerpt) "Servo content processes are separate (multiprocess: true) but the runtime currently sets sandbox: false."
- fit: corroboration only; forks, not upstream. Low weight.

A5. Verso blog 0.1, Wu Yuwei (c. 2024)
- link: https://wusyong.github.io/posts/verso-0-1/
- [F] (excerpt) "Servo actually has multiprocess mode but it only supports Linux and macOS. I feel like multiprocess is a must have feature after Spectre. At least we should provide some basic site isolation."
- fit: names the Spectre gap. A single process cannot stop Spectre-class reads; verification cannot cover it. Must be a stated non-goal or paired with a mitigation (see C3). [I]

A6. Servo event loops, constellation, and pipelines
- links: https://github.com/servo/servo/blob/main/components/constellation/constellation.rs ; https://medium.com/@polyglot_factotum/programming-servo-zen-and-the-art-of-removing-blocks-from-your-system-51c1b7d404e3 ; https://doc.servo.org/constellation/pipeline/index.html
- [F] (excerpt) code warns "Double-setting an event loop for {host:?}": event loops are keyed per host within a browsing context group.
- [F] (excerpt) Terzian: ScriptThread "essentially matches the spec concepts of a 'similar-origin-window-agent' and its associated 'event-loop'".
- [F] (excerpt) script-initiated loads are checked with same_origin_domain; constellation/WebDriver loads always allowed (see issue #23373).
- fit: gives the unit of isolation (event loop = agent). Verify "pipelines of different agent keys never share a script thread/realm/JS heap." Small, finite, state-machine-like. [I]

A7. Servo network-partition-key work: PR #49252, issue #49228 (Oct 2026)
- links: https://github.com/servo/servo/pull/49252 ; https://github.com/servo/servo/issues/49228
- [F] (excerpt) "Partition CORS preflight cache by top-level site", keyed by `network_partition_key` from the request's client.
- [F] swervo PR #46 (fork): "HTTP cache entries were keyed only by resource URL, so the same third-party resource could expose one top-level site's cached response to another" (excerpt).
- fit: shows storage/cache partitioning is being added piecemeal, with no model. Target for a keyed-map invariant: every persistent store access is keyed by a partition key derived from trusted state. [I]
- [I] I found no upstream Servo issue titled "site isolation" or a Servo sandbox/storage-partition formal model. Absence from search, not proof of absence.

## B. Formally verifying isolation or noninterference in Rust or browsers

B1. Quark, Jang, Tatlock, Lerner, USENIX Security 2012
- link: https://www.usenix.org/system/files/conference/usenixsecurity12/sec12-final217.pdf ; https://quark.goto.ucsd.edu/
- [F] (excerpt) Coq-verified kernel; "specification implies several security properties, including tab non-interference, cookie integrity and confidentiality, and address bar integrity".
- [F] (excerpt) kernel 859 LOC, 268-line trace spec, 142 lines of policy; ~6 person-months.
- [F] (excerpt) limitation: "does not prevent all cookie exfiltration attacks".
- fit: best template for the SPEC (tab noninterference over message traces). But it assumes OS-process sandboxes for tabs, the very thing we remove; so Quark's TCB assumption is what we must replace. Reuse the property statement, not the proof. [I]

B2. IBOS reachability-logic verification (2020)
- link: https://arxiv.org/pdf/2005.12232
- [F] title: "Verification of the IBOS Browser Security Properties in Reachability Logic". Text unreadable to my fetch; contents not verified.
- fit: another message-level browser-kernel model; secondary to Quark. [I]

B3. WebSpec, S&P 2023
- link: https://arxiv.org/pdf/2201.01649
- [F] "a formal browser model in Coq that formalizes a core set of Web platform components, including well-established ones (cookies, SOP, CORS, etc.) as well as recent ones (e.g., CSP level 3 and Trusted Types)" (excerpt).
- [F] for storage "they model only localStorage" (excerpt).
- fit: reusable spec of what SOP/cookie/CORS must do, and a trace verifier to test it against Servo traces. Does not model processes or partitioning. [I]

B4. Akhawe, Barth, Lam, Mitchell, Song, "Towards a Formal Foundation of Web Security", CSF 2010
- link: https://www.adambarth.com/papers/2010/akhawe-barth-lam-mitchell-song.pdf
- [F] (excerpt) subset implemented in Alloy; browser model includes "some amount of persistent storage, such as a cookie store"; attackers: network and gadget.
- fit: cheap bounded-checking of the partition-key design before coding proofs. Alloy can only refute, not prove (per WebSpec authors, excerpt). [I]

B5. WIM, Fett, Kuesters, Schmitz (2014) and WebSpi (ProVerif)
- links: https://arxiv.org/pdf/1403.1866 ; https://arxiv.org/pdf/1411.7210
- [F] (excerpt) the browser model "captures the concepts of windows, documents, and iframes as well as new technologies, such as web storage and cross-document messaging".
- fit: protocol-level, not implementation. Low priority. [I]

B6. COWL, Stefan et al., OSDI 2014
- link: https://www.usenix.org/conference/osdi14/technical-sessions/presentation/stefan
- [F] "adds label-based mandatory access control to browsing contexts in a way that is fully backward-compatible with legacy web content" (excerpt).
- [F] labels "record the origins whose information a context has read" (excerpt).
- fit: a runtime IFC design, prototyped in Firefox and Chromium, not proven. Its labels could serve as the ghost state in a noninterference proof of Servo (label = origin set per realm). [I]

B7. TickTock, Rindisbacher et al., SOSP 2025 (Flux)
- link: https://dl.acm.org/doi/10.1145/3731569.3764856
- [F] "uses Flux, an SMT-based Rust verifier, to formally specify and verify process isolation" (excerpt); ~3.5 KLOC annotations over 22 KLOC Rust; found 5 bugs in MPU config + 2 in interrupt handling.
- [F] "aims to retrofit verification into an existing production kernel" (excerpt).
- fit: closest precedent in method (retrofit onto production Rust, refinement types, isolation = memory-region disjointness). But memory-region isolation, not information flow, and the code is small and unsafe-heavy (kernel). Servo is ~huge and uses SpiderMonkey (C++). Use for narrow modules only. [I]

B8. Atmosphere, SOSP 2025 (Verus)
- link: https://dl.acm.org/doi/10.1145/3731569.3764821
- [F] "prove its functional correctness, i.e., refinement of a high-level specification, with Verus" (excerpt); 6K LOC, proof:code 3.32:1, <20 s verify.
- [F] earlier KISV '23: spec requires "kernel components do not overlap" (excerpt).
- fit: isolation by refinement of a spec, not noninterference. Good for a small trusted "tab table / handle table" core (kernel-like data structure). [I]

B9. VeriSMo, OSDI 2024 (Verus)
- link: https://www.usenix.org/system/files/osdi24-zhou.pdf
- [F] "implemented in Rust and verified using Verus" (excerpt); TickTock paper says Verus is used "to verify correctness, confidentiality, and integrity".
- fit: one of few Rust proofs that mention confidentiality; check its exact noninterference-style statement before citing. [I] (not read).

B10. Kani at Firecracker: VanHattum et al., ICSE-SEIP 2022; Kani blog 2022, 2023; "Kani: A Model Checker for Rust" arXiv 2607.01504
- links: https://cs.wellesley.edu/~avh/dyn-trait-icse-seip-2022-preprint.pdf ; https://model-checking.github.io/kani-verifier-blog/2023/08/31/usingkani-to-validate-security-boundaries-in-aws-firecracker.html
- [F] "Isolation between guest VMs requires that no input from a guest, no matter how malformed, can cause Firecracker to panic."
- [F] (excerpt) Firecracker: 34 harnesses in 21 minutes in CI.
- fit: "isolation" here = no panic/UB on hostile input. That is robustness, not noninterference. Useful for hostile-message parsing at the Servo boundary, and as CI. Kani checks one execution; noninterference would need hand-built self-composition (my inference from the search tool's note). [I]

B11. Prusti + noninterference, ETH MSc proposal (A. Pinazza)
- link: https://ethz.ch/content/dam/ethz/special-interest/infk/chair-program-method/pm/documents/Education/Theses/Alexandre_Pinazza_MS_Description.pdf
- [F] "extend Prusti with the ability to check for noninterference as done by Eilers et al." (excerpt)
- fit: proposal only; no evidence of a finished tool. Prusti itself is in maintenance mode as far as I know. [I]

B12. Flowistry, Crichton et al., PLDI 2022
- link: https://arxiv.org/abs/2111.13662
- [F] "We prove the system's soundness as a form of noninterference using the Oxide formal model of Rust." (excerpt) "modular flows are identical to whole-program flows in 94% of cases."
- fit: ownership-based IFC analysis of Rust, usable as a bug-finding lint for data flows from tab-A types to tab-B sinks. Not a verifier of Servo itself, and it ignores unsafe/FFI. [I]

B13. Aeneas/Charon (Lean) and hax (F*, Lean, Rocq, ProVerif)
- links: https://lean-lang.org/use-cases/aeneas/ ; https://github.com/cryspen/hax
- [F] "Aeneas translates Rust's memory model and borrow semantics into a purely functional representation" (excerpt); targets safe Rust.
- [F] hax: "high assurance translations of a large subset of Rust into formal languages such as Lean, F* or Rocq"; ProVerif backend experimental.
- fit: the only options where a full noninterference (relational, 2-run) statement can be proven in a real proof assistant over extracted code. Cost: extracted code must be safe, small, and Aeneas-supported. Fine for a pure core (routing/keying logic), impossible for the whole of Servo. [I]

B14. Creusot (Why3)
- [F] (excerpt) "Why3-based deductive verification of annotated Rust" (arXiv 2605.30106 survey). I found no noninterference work in Creusot. Fit: possible for pure cores; no precedent. [I]

## C. SpiderMonkey compartments, realms, and Fission

C1. Andreas Gal, "Compartments", 2010
- link: https://andreasgal.com/2010/10/13/compartments/
- [F] (excerpt) every cross-origin object lives in its own compartment, so cross-origin access can only go through a wrapper; replaced Firefox 3.6's hand-inserted, dynamically checked wrappers.
- fit: the design is exactly "membrane per origin". Policy is static per compartment pair. [I]

C2. Firefox Source Docs, Script Security
- link: https://firefox-source-docs.mozilla.org/dom/scriptSecurity/index.html
- [F] (excerpt) "When code in compartment A touches an object in compartment B, it gets a cross-compartment wrapper"; cross-origin compartments get cross-origin wrappers, same-origin different-global get transparent wrappers.
- fit: the existing, reviewed spec of a membrane. Servo/SpiderMonkey already has these wrappers; a single process relies on them. Verifiable property: no raw cross-compartment pointer escapes other than via wrapper. Not machine-verifiable across C++ SpiderMonkey with these tools. [I]

C3. Project Fission, Mozilla wiki
- link: https://wiki.mozilla.org/Project_Fission
- [F] "Site Isolation is a security feature that offers additional protection in case of large classes of security bugs."
- [F] "With Site Isolation, pages and frames are executed in processes dedicated to their origin."
- [F] (excerpt, Mozilla Hacks 2020, https://hacks.mozilla.org/2020/03/future-proofing-firefoxs-javascript-debugger-implementation/) with Fission "cross-origin references between compartments would become much less common".
- [I] Mozilla itself judged compartments insufficient against compromise and Spectre and moved to processes. This is the strongest argument against single-process claims: compartments are an in-process membrane, and Fission exists because they were not enough. Our verified claim must be scoped to logic/API-level isolation, with memory-safety bugs in SpiderMonkey (C++) and Spectre outside the proof.

C4. Reis et al., "Site Isolation: Process Separation for Web Sites within the Browser", USENIX Security 2019
- link: https://www.usenix.org/system/files/sec19-reis.pdf
- [F] (excerpt) Chrome's site isolation uses web origins as the main way to tell "sites" apart at the process level.
- fit: states the threat model (compromised renderer, Spectre) that justifies processes. Use as the explicit list of threats the single-process design cannot cover. [I]

## D. Gaps found [I]
- No Rust-based browser engine with a machine-checked noninterference theorem exists in what I found.
- No verified storage/cache partition-key model for a browser (WebSpec models localStorage only).
- No verification of SpiderMonkey compartment wrappers.
- Nothing combines "single address space" + "formal tab isolation" for a browser. Closest: Quark (processes), TickTock/Atmosphere (kernels).

## E. Ranked recommendation (tool + target) [I]
1. Quark-style trace spec + Aeneas/Lean (or hax->F*) on a small extracted "isolation kernel": the per-tab/agent keying and routing layer (pipeline -> agent key -> allowed stores, net requests, IPC endpoints). Prove tab noninterference over message traces. Reason: only combination giving a real noninterference theorem; target is small and pure; it formalises exactly what servo-ohos #16 found missing.
2. Verus or Flux on the data structures backing that layer (handle tables, partition-keyed maps for cookies/HTTP cache/preflight cache/storage): prove "every access is keyed by a trusted partition key; keys never alias". Reason: TickTock and Atmosphere show it scales to ~10-20 KLOC; refinement is cheaper than relational proofs. Flux if retrofitting into existing code; Verus if writing new code.
3. Kani harnesses on every boundary parser and IPC/message decoder and the "request origin must match pipeline origin" check. Reason: cheap, CI-able, proven at Firecracker scale; covers hostile-input robustness, not noninterference.
4. Alloy or WebSpec model of the partition-key design, written first. Reason: cheap refutation before investing in proofs; WebSpec gives SOP/cookie/CORS baseline semantics.
5. Flowistry as a lint for cross-tab data flows (no soundness over unsafe). Optional.
Out of scope, say so explicitly: SpiderMonkey memory safety (C++), unsafe/FFI in Servo, Spectre/side channels, OS and GPU drivers. Fission's history (C3) is the evidence these matter.
Skip: Prusti (proposal only), Creusot (no precedent), IBOS, WIM.
