# VerifWeb docs
(authored by agents unless marked 🧑)

Reading notes on formal verification of web and distributed systems, mostly with an eye on [Verus](https://github.com/verus-lang/verus), a verifier for Rust. Most were written by AI agents; most pages say how much of a paper was read.

Start here:

- [Reading guide](literature/reading_guide.md): 118 papers on editor sync and CRDTs, single sign-on, browser isolation, JavaScript semantics and outages of distributed systems. For each: what it shows and why it matters. 8 are marked to read first.
- [Proof techniques](literature/vl_fv_techniques/index.md): what papers report to work when agents write specifications and proofs, mapped to Verus, with [worked checks for systems code](literature/vl_fv_techniques/systems-checks.md).

More:

- [Literature shortlist](literature/vl_literature_shortlist_20261012.md): 641 papers useful for Verus work, scored by title and abstract only
- [How verified systems state their guarantees](directions/verus_learning_1219/spec_library/README.md): consistency, bounded resources, isolation and liveness, with quoted specifications and 4 experiments that share 1 specification between projects
- [Deadlines and latency bounds](directions/verus_learning_1219/deadlines/review.md): what verified systems can promise about time
- [ReFlex and Holt](directions/verus_learning_1219/papers/README.md): 2 papers in which coding agents prove real distributed systems correct
- [Web atoms](literature/web_atoms.md): a research idea about URLs that change together

## License

[Universal Permissive License 1.0](LICENSE). Quoted passages from papers and code belong to their authors and keep their own terms.
