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
- [Raft membership changes](verification/raft_membership/REPORT.md): a proof about the quorum code of openraft, transliterated by hand
- [Verified web backend](directions/verified_backend/README.md): which parts a verified Rust web server needs, with [a verified routing and access gate](verification/app_layer/README.md)
- Smaller memory use of web apps, with proof that behavior stays the same:
    - [where the memory of Rust/Wasm apps goes](directions/memory_wasm/measure.md)
    - test apps: [spreadsheet](directions/memory_wasm/sheet_app/README.md), [vector editor](directions/memory_wasm/graphite_ceiling/README.md)
    - [is the smaller cell store the same as the original?](directions/memory_wasm/equiv_test/README.md)
    - [space-saving containers, proven once](directions/memory_wasm/proven_containers/README.md)

## License

[Universal Permissive License 1.0](LICENSE) for our own text and code. Some patches and proofs contain code of others under its own license: [list](THIRD_PARTY.md). Quoted passages from papers and code belong to their authors and keep their own terms.
