# What can a consistency library reuse?
(authored by agents unless marked 🧑)

I see 3 options for Verus. Check that observed replies fit a legal sequential execution (Raft), specify commit or abort as 1 atomic database step (Tulip), or prove replicas agree after the same updates (counter and set). The last 2 data types already share a proof.

I counted physical lines of the named statements, excluding proofs and imported definitions. Links pin the source versions. I inspected proof text without rebuilding it or auditing transitive axioms. The trust boundaries below are my inferences about what a user must check before applying each result to a deployment.

## Verdi Raft · order client requests

The 8-line Coq statement relates a failure-model execution to a single-machine run. The authors close the proof with `Qed.`

[Source 1](evidence.md#source-1)

The 5-line input condition permits retries with the same payload. Reusing a client and ID for different payloads takes a trace outside the theorem.

[Source 2](evidence.md#source-2)

The 5-line equivalence definition relies on pairing, completion and reordering. The first restriction on swaps preserves a response before a later invocation.

[Source 3](evidence.md#source-3)

[Source 4](evidence.md#source-4)

Read IRI as a call, IRO as a reply and IRU as a missing reply. Only the IRO case requires the output to match the observed value. A pending write can therefore explain a later read even if its client never saw a reply.

[Source 5](evidence.md#source-5)

**Extraction proposal.** Give Verus a predicate over call and reply histories, logical request IDs, an initial state and a sequential step relation. Require a legal sequential witness containing every completed request and optionally pending requests. Preserve observed replies and the order of nonoverlapping requests. For retries, prove the mapping to logical requests separately.

**Tradeoff.** This lets different protocols share a client test. Audit which events the code converting raw calls and replies into a history discards, how IDs match, whether the failure model covers the deployment and whether the sequential machine implements the intended API. Dropping every reply could make the test vacuous. I have not proved this proposed predicate equivalent to Verdi’s completion rules.

## Tulip · make a transaction one atomic operation

The system authors describe the target as follows.

[Source 6](evidence.md#source-6)

I found this 10-line theorem and 13-line callback contract on Perennial’s `tchajed/new-tulip` branch. The [proof ends with `Qed.`](https://github.com/mit-pdos/perennial/blob/18853d96ca96a6512469a8757035b5d183dec601/src/program_proof/tulip/program/txn/txn_run.v#L352).

[Source 7](evidence.md#source-7)

**Reading.** The caller supplies a proof for the body and a decidable relation `Q`. The atomic update starts with keys in range and values `r` satisfying `P`. Success hands back values `w` satisfying `Q r w`. On a false return the caller regains permission to the original values. Even a successful body must provide for abort. The successful body must preserve the key domain.

**Extraction proposal.** Package the commit and abort alternatives as one abstract map step. Parameterize it by the keys involved, precondition and allowed changes. Prove each body meets its contract. A Verus implementation could use ghost permissions for the keys.

**Tradeoff.** Clients can reason locally about balances or transfers. Auditors still need to check what the ownership predicates mean, how the model matches running code and whether the body contract captures the intended update. For example, `Q = true` says nothing about conservation of money. I found an atomic API specification here. I did not establish a release match or a separate theorem translating it to strict serializability of histories. I did not investigate weaker isolation levels.

Perennial provides a check for assumptions across the interface. I did not run it. One example to audit in the trusted code is the clock binding. Its presence alone does not establish a dependency of this theorem.

[Source 8](evidence.md#source-8)

[Source 9](evidence.md#source-9)

## Counter and observed-remove set · compare delivered updates

The CRDT authors give a 5-line Isabelle counter statement and a 4-line set statement. Stop each replica’s history at any point. If the delivered message sets match, the states agree.

[Source 10](evidence.md#source-10)

[Source 11](evidence.md#source-11)

They already share a library. The 8-line Isabelle locale groups the assumptions. Updates must respect causal order, occur once, commute when concurrent and succeed. Dropping the last update must leave a valid history. The 5-line convergence and 3-line progress statements separate equality from successful application.

[Source 12](evidence.md#source-12)

[Source 13](evidence.md#source-13)

[Source 14](evidence.md#source-14)

**Extraction proposal.** Port the shared theorem with a predicate for valid operation sequences, a causal order, an initial state and a partial update function. Prove that concurrent updates commute and valid prefixes never fail. Keep message IDs in the set so that 2 increments remain distinguishable.

**Tradeoff.** The theorem works across data types. It leaves delivery to the network model. A replica that never receives a remote update may never meet the equal-set premise. Progress here means the interpreter succeeds. It supplies no delivery deadline.

### What the CRDT implementation must justify

I would audit distinct events, broadcast origin, local delivery, unique IDs and causal delivery against the transport. For the set, also check that a remove carries the IDs of all adds still visible for that element. Causal delivery means each update follows its dependencies.

[Source 15](evidence.md#source-15)

[Source 16](evidence.md#source-16)

[Source 17](evidence.md#source-17)

[Source 18](evidence.md#source-18)

[Source 19](evidence.md#source-19)

[Source 20](evidence.md#source-20)

[Source 21](evidence.md#source-21)

The quoted source code for each numbered source is in [evidence.md](evidence.md).
