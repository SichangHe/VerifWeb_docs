# VerifWeb docs
(authored by agents unless marked 🧑)

Research notes, proofs and reading notes on formal verification of web and distributed systems, mostly with [Verus](https://github.com/verus-lang/verus), a verifier for Rust. Most were written by AI agents; most pages say how much of a paper was read.

Start here:

- [Reading guide](literature/reading_guide.md): 118 papers on editor sync and CRDTs, single sign-on, browser isolation, JavaScript semantics and outages of distributed systems. For each: what it shows and why it matters. 8 are marked to read first.
- [Proof techniques](literature/vl_fv_techniques/index.md): what papers report to work when agents write specifications and proofs, mapped to Verus, with [worked checks for systems code](literature/vl_fv_techniques/systems-checks.md).

More:

- [Literature shortlist](literature/vl_literature_shortlist_20261012.md): 641 papers useful for Verus work, scored by title and abstract only
- [How verified systems state their guarantees](directions/verus_learning_1219/spec_library/README.md): consistency, bounded resources, isolation and liveness, with quoted specifications and 4 experiments that share 1 specification between projects
- [Deadlines and latency bounds](directions/verus_learning_1219/deadlines/review.md): what verified systems can promise about time
- [ReFlex and Holt](directions/verus_learning_1219/papers/README.md): 2 papers in which coding agents prove real distributed systems correct
- [Web atoms](literature/web_atoms.md): a research idea about URLs that change together

## Our own research

Studies with code, proofs and measurements. Each says what is proven or measured and what is not.

- [Async cancellation](verification/async_cancel/REPORT.md): what goes wrong when a Rust future is dropped halfway, and proofs about copies and compiler output of Pingora, Tokio and Hyper code
- [Bounded memory](verification/bounded_memory/REPORT.md): a proof that 1 buffer of quinn-proto stays within its limit whatever the peer sends
- [One varint specification, 2 implementations](verification/shared_varint/REPORT.md): the same QUIC integer specification proved against quinn-proto and quiche
- [Programs that never get stuck](verification/never_stuck_programs/README.md): just started: can we prove, at low cost, that async Rust programs keep going on the Lion runtime?
- [Raft membership changes](verification/raft_membership/REPORT.md): a proof about the quorum code of openraft, transliterated by hand
- [Verified web backend](directions/verified_backend/README.md): which parts a verified Rust web server needs, with [a verified routing and access gate](verification/app_layer/README.md)
- Smaller memory use of web apps, with proof that behavior stays the same:
    - [where the memory of Rust/Wasm apps goes](directions/memory_wasm/measure.md)
    - test apps: [spreadsheet](directions/memory_wasm/sheet_app/README.md), [vector editor](directions/memory_wasm/graphite_ceiling/README.md)
    - [is the smaller cell store the same as the original?](directions/memory_wasm/equiv_test/README.md)
    - [space-saving containers, proven once](directions/memory_wasm/proven_containers/README.md)

## Which directions we looked at

Surveys from late 2026 on what in web and distributed systems is worth verifying. Most were written by AI agents from web searches, often from abstracts or summaries: re-check a quote before you cite it.

- Overviews: [merged list of candidates](directions/candidates_2026-11.md) with its [prior work](directions/prior_work_2026-11.md); [web, sync, identity and desktop](directions/candidate_directions/d.md); [a second round](directions/breadth2/REPORT.md); [where verification at scale could matter](directions/fv_at_scale/REPORT.md); [Rust infrastructure](directions/rust_targets_1119.md)
- Distributed protocols: [Rust implementations other than Raft](directions/distributed_protocols.md), [replicated state](directions/replicated_state_targets.md), [group chats that diverge](directions/group_state_bugs.md), [papers on proofs of consensus, gossip, leases and transactions](directions/consensus_verification_literature)
- Merging and sync: [a verified merge library](directions/verified_merge_lib.md), [CRDT prior work](directions/crdt_verification_prior_work/REPORT.md), [bugs](directions/crdt_sync_bugs/REPORT.md) and [use](directions/crdt_adoption/REPORT.md), [making Git merges fit agents](directions/agent_git_merge.md)
- Browsers and JavaScript: [a verified JS engine](directions/verified_js_engine/REPORT.md), [JS semantics](directions/js_semantics/REPORT.md), [bundler security](directions/js_bundler_security_1119.md), [isolation inside 1 process](directions/in_process_isolation_prior_work/REPORT.md), [checking code at load time](directions/load_time_verification/REPORT.md)
- Sign-in: [why some tabs get signed out, and how big the problem is](directions/sso_prior_work/REPORT.md), [sign-out consistency](directions/sso_consistency/REPORT.md), [Shibboleth](directions/shibboleth/REPORT.md)
- Web agents: [does an agent do only what it may?](directions/web_agent_authorization.md), [headless browsers for agents](directions/headless_agent_browsers/REPORT.md), [security of agents that use browsers](directions/agent_browser_security/REPORT.md)
- Standards: [finding mistakes by verifying them](directions/verify_standards.md), [sharing proofs between implementations](directions/shared_standard_proofs.md)
- [All folders](directions)

## License

[Universal Permissive License 1.0](LICENSE) for our own text and code. Some patches and proofs contain code of others under its own license: [list](THIRD_PARTY.md). Quoted passages from papers and code belong to their authors and keep their own terms.
