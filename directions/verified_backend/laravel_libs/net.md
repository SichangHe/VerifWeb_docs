# Libraries: networking, TLS, databases, cloud, telemetry, crypto
(authored by agents unless marked 🧑; Dec 24 2026)

How to read the evidence:
- Line counts are whole files (comments and tests included) unless said otherwise.
- "Source not on disk" = the crate is not in the cargo registry here. Where I read it, I fetched it from GitHub (tag or main, said in the entry).
- "Opened" = I fetched the page (through a tool that returns a model summary, not raw text). "Search only" = I saw search excerpts.
- "Nothing found" means one web search (or prior_work.md), so it is weak evidence.
- No builds, no tests. Bugs suspected below are from reading code only.

## HTTP stack

### hyper (1.13.0)
- HTTP/1 and HTTP/2 protocol engine under axum and reqwest.
- Spec: bytes on one connection are cut into requests exactly as RFC 9112 says (no request smuggling); responses leave in request order. Liveness: every accepted request eventually gets a response or a connection error, if the handler returns and the peer keeps reading.
- Verified: nothing found for hyper. Verified HTTP/1 parsers that are other code: verilith (see prior_work.md §3).
- Size: about 23k; HTTP/1 core (role, conn, decode, dispatch) about 7k. Concurrent async state machines.

### h2 (0.4.21)
- HTTP/2 streams, flow control, HPACK header compression (under hyper).
- Spec: never send more data than the peer's window; stream states follow RFC 9113; per-peer memory stays bounded under reset floods. Liveness: a stream waiting for send capacity gets some once the peer opens the window (no stream starves).
- Verified: nothing found for h2. verilith-hpack is a different, Verus-proved HPACK ([opened](https://docs.rs/verilith-hpack/latest/verilith_hpack/)); its docs say the whole-block round trip is not itself a theorem.
- Size: about 23k; flow_control.rs 269, prioritize.rs 946, hpack about 2.5k. Plain code behind one lock, plus wakers.

### hyper-util (0.1.21): client connection pool
- client/legacy/pool.rs keeps idle connections per host and hands them to waiters (used by reqwest).
- Spec: an HTTP/1 connection has at most one user at a time; a closed one is never handed out; idle per host stays at or below the limit. Liveness: a waiter gets a connection or an error once one is returned (FIFO, cancelled waiters skipped).
- Verified: nothing found (searched "verified connection pool").
- Size: 1125 with tests. One mutex plus oneshot channels. The full promise also depends on client.rs (1712), which races "wait for idle" against "open a new one".

### hyper-util: graceful shutdown
- server/graceful.rs: tell all connections to finish, wait for them (server shutdown).
- Spec: Liveness: shutdown() returns once every watched connection has finished, provided each finishes after being told. No watched connection misses the signal, also if watching starts late.
- Verified: nothing found (general searches only).
- Size: under 200 without tests, on tokio's watch channel.

### axum, axum-core (0.8.9, 0.5.6)
- Web framework: routing, extractors, serve loop.
- Spec: each request reaches exactly the handler for its method and path; body limits are enforced before buffering. Liveness: graceful shutdown ends once in-flight requests end.
- Verified: nothing found (prior_work.md §4).
- Size: about 19k; serve/mod.rs 728. Mostly plain generic code.

### matchit (0.8.4)
- URL router tree inside axum.
- Spec: insert rejects ambiguous routes; lookup returns the most specific matching route and its parameters, whatever the insertion order. Example: with /users/new and /users/{id}, "new" goes to the first.
- Verified: nothing found (prior_work.md §4: no verified Rust router).
- Size: 1.7k, tree.rs 878. A little unsafe (6 lines mention it), no concurrency.

### http, http-body, http-body-util, httparse, http-range-header
- Request/response types, streaming body trait, HTTP/1 head parser, Range header parser.
- Spec: parser accepts only the RFC grammar, says "need more" on any prefix, never reads out of bounds. Body: after end-of-stream no more frames; a length limit is never exceeded. Range: returned ranges lie inside the file.
- Verified: nothing found (searched "Kani httparse hyper http").
- Size: httparse lib.rs 2.8k with much unsafe/SIMD (84 lines mention unsafe in src). Others plain. http-range-header source not on disk, not checked.

### tower-http (0.6.11; 0.7.1 not on disk)
- Middleware: CORS, compression, static files, timeouts, tracing.
- Spec: static serving never leaves the root directory, for any percent-encoded path; CORS headers are sent only for allowed origins; a timeout layer always answers by the deadline.
- Verified: nothing found. verilith-server proves path confinement for its own code (prior_work.md).
- Size: about 25k; serve_dir about 1.4k without tests. Plain.

### reqwest (0.13.4 read; names.txt has 0.13.5)
- HTTP client Laravel Rust offers to applications.
- Spec: credentials are not forwarded to another host on redirect; redirect count is bounded; certificates are checked unless turned off. Liveness: with a timeout set, every request ends.
- Verified: nothing found (not searched by name).
- Size: about 20k. Pooling is hyper-util's.

### tokio-tungstenite (0.21 on disk, 0.29 wanted), tungstenite (0.29.0)
- WebSocket (RFC 6455).
- Spec: messages arrive whole, in order, unchanged; size limits hold; after close starts no data is sent. Liveness: a ping is eventually answered and a close completes, if the user keeps reading and writing.
- Verified: nothing found (searched "verified WebSocket"; only an application-specific Go proof, search only).
- Size: protocol/ about 2.7k. Plain sans-I/O state machine; good proof shape.

## TLS

### rustls (0.23.48), tokio-rustls (0.26.6)
- TLS 1.2/1.3 for server, client, database connections.
- Spec: application data flows only after the peer is authenticated and keys agree; no downgrade; truncation is reported, not silent. Liveness: handshake completes or fails if the peer keeps sending.
- Verified: nothing found (searched rustls + Verus/hax/Kani/Aeneas). Bertie is a separate verified TLS 1.3 (prior_work.md §2).
- Size: tens of thousands (not counted). Small parts: limited_cache.rs 270 and ticketer.rs 365 (ticket key rotation). Plain plus some locks.

### rustls-webpki (0.103.17)
- Certificate chain and name checking.
- Spec: accept only if a signed chain to a trusted root exists with valid dates, usages, name constraints and hostname; search work is bounded.
- Verified: nothing found. Verdict is a different X.509 validator in Verus ([paper](https://par.nsf.gov/servlets/purl/10666143), search only).
- Size: verify_cert.rs 1.5k. Plain, no I/O.

### aws-lc-rs, aws-lc-sys (1.19.0, 0.47.0)
- Crypto for rustls: a Rust wrapper over AWS's C and assembly library.
- Spec: each primitive computes its standard; secret-independent timing; wrapper never reuses a nonce under one key.
- Verified: parts of the C/assembly. SAW proofs of SHA-384/512, HMAC-SHA384, AES-KW, AES-GCM-256 with limits such as AAD not covered ([opened](https://github.com/awslabs/aws-lc-verification)). s2n-bignum HOL Light proofs for elliptic curves and ML-KEM (linked from that page). Nothing found for the Rust wrapper.
- Size: huge C; wrapper is unsafe FFI (aead.rs 1.2k).

### ring (0.17.14)
- Smaller crypto library, also used by TLS crates.
- Spec: as above.
- Verified: partly by origin. It ships third_party/fiat (seen on disk), field arithmetic generated with Coq proofs by [fiat-crypto](https://github.com/mit-plv/fiat-crypto) (opened; its Rust/C printing backends are unproved). The rest: not checked.
- Size: large C/assembly plus unsafe FFI.

## Databases

### tokio-postgres (0.7.19), postgres-protocol (0.6.13), postgres-types
- PostgreSQL client. Source not on disk, not read.
- Spec: the n-th response goes to the n-th pipelined query, even if a caller drops its future; parameters are never parsed as SQL; decoders never panic on server bytes. Liveness: every query future ends with rows or an error, if the connection task is polled.
- Verified: nothing found (searched "verified postgres wire protocol").
- Size: not checked. Connection task plus channels.

### mysql_async (0.37.1 from GitHub tag), mysql_common (0.37.3, not read)
- MySQL client with its own pool.
- Spec: open connections never exceed max; a free slot is used by the oldest waiter. Liveness: if connections keep being returned, every waiting get_conn that is not cancelled is eventually served.
- Verified: nothing found (searched pool hang / lost wakeup; no matching report seen, search only).
- Size: waitlist 161, get_conn 162, recycler 298, pool/mod.rs about 300 without tests. One mutex plus a background task.
- SUSPECTED BUG 1 (leak): get_conn dropped while health-checking an idle connection. Drop calls cancel_connection() only in state Connecting, not Checking. The idle connection has no pool pointer, so dropping it does not lower `exist`. Repeat max times and no connection can ever be opened.
- SUSPECTED BUG 2 (lost wakeup): a returned connection pops waiter A and wakes it. A is dropped (timeout) before polling. unqueue finds nothing and wakes nobody. Waiter B stays asleep beside an idle connection; newer callers queue behind B.
- Both need a test before anyone repeats them. [get_conn.rs](https://raw.githubusercontent.com/blackbeam/mysql_async/master/src/conn/pool/futures/get_conn.rs) on master looked the same for bug 1 (opened).

### rusqlite (0.43.0; not on disk), libsqlite3-sys (0.40.0; not on disk)
- Safe wrapper and C bindings for SQLite (embedded database).
- Spec: no safe Rust call sequence causes memory unsafety (statements cannot outlive their connection; callbacks cannot unwind into C); an uncommitted transaction is rolled back on drop.
- Verified: nothing found. An unfinished AI translation of SQLite C into Rocq exists ([forum](https://sqlite.org/forum/info/15a83c3a9df01cdd), search only). Search also reported advisory RUSTSEC-2026-0459 for bundled SQLite below 3.54.0; not checked which version 0.40.0 bundles.
- Size: SQLite is very large C; wrapper is unsafe FFI.

### redis (1.8.4; not on disk, main branch read)
- Redis client for cache, queues, sessions.
- Spec: on a shared (multiplexed) connection each reply goes to its own command, also after timeouts. Liveness: after the server returns, the ConnectionManager eventually serves commands again; no command waits forever when a response timeout is set.
- Verified: nothing found (searched "verified redis client").
- Size: connection_manager.rs 853, multiplexed_connection.rs 1825. Async, ArcSwap, channels.

## AWS SDK

### aws-smithy-runtime (and runtime-api, async, types); source not on disk, main read for the retry bucket
- Shared engine of the S3, SQS and SES clients: retries, backoff, timeouts.
- Spec: attempts are at most the configured maximum; retries in an outage are limited by a shared token bucket; capacity stays within [0, max]. Liveness: every operation ends by its operation timeout; after successes the bucket refills, so retrying resumes.
- Verified: nothing found (searched "verified retry token bucket"; only small unrelated projects).
- Size: client/retries/token_bucket.rs 1069 with tests, about 400 core. Atomics plus a semaphore. From reading: add_permits reads then adds without a lock, and the fractional f32 counter is load then store, so races can overfill or lose tokens. Not tested.

### aws-sdk-s3, -sqs, -sesv2, -sts, -sso, aws-config, aws-sigv4 and other aws-smithy-*
- Generated API clients, credentials, request signing, encodings. Source not on disk.
- Spec: SigV4 signature equals AWS's definition for the bytes actually sent; cached credentials are refreshed before expiry. Liveness: a credential refresh that fails does not block later callers forever.
- Verified: nothing found (not searched by name).
- Size: generated code is very large; sigv4 is plain and small (not counted).

## Telemetry

### opentelemetry, opentelemetry_sdk, opentelemetry-otlp (0.33.1; SDK not on disk, tag read)
- Traces and metrics export.
- Spec: recording a span never blocks the request; queue memory is bounded; drops are counted. Liveness: every accepted span is eventually exported (successfully or not), and shutdown/force_flush return within their timeout.
- Verified: nothing found (searched processor + TLA+/Kani).
- Size: trace/span_processor.rs 2361 with docs and tests; batch processor about 500. One worker thread, two bounded channels, a few atomics.

## Laravel bridges

### inertia-laravel-rust (0.1.2), laravel-vite-rust (0.1.1)
- Inertia page protocol; Vite manifest to HTML asset tags. Sources not on disk, not read; description from the names.
- Spec: partial reloads return exactly the asked props; data embedded in HTML cannot break out of its attribute or script; a stale asset version forces a full reload; tags include every CSS/JS dependency in the manifest.
- Verified: nothing found (not searched).
- Size: not checked.

## Crypto building blocks

### aes, aes-gcm, cbc, chacha20 (0.9.4, 0.11.1, 0.2.1, 0.10.2)
- Encryption for cookies and Laravel's Crypt; chacha20 also drives random generators.
- Spec: decrypt(encrypt(x)) = x; output matches FIPS 197 / SP 800-38D / RFC 8439; GCM rejects any altered input; timing independent of secrets. CBC alone does not detect tampering, so a MAC must be checked first.
- Verified: RustCrypto's fixsliced AES-128 in ACL2 via Aeneas, real code, 32-bit software path only ([opened abstract](https://arxiv.org/abs/2612.05755)). A Verus fork of chacha20 exists ([opened](https://github.com/oliversssf2/chacha20-verus)) but the page does not say what is proved. GCM and CBC crates: nothing found. Verified alternatives: [libcrux](https://github.com/celabshq/libcrux) (opened; status is per crate, not checked).
- Size: cores are hundreds of lines each plus unsafe SIMD backends (not counted).

### hmac, sha1, sha2, md-5
- Hashes and MACs for signed URLs, cookies, database auth.
- Spec: output equals the standard for any split of input into update() calls.
- Verified: nothing found for these crates. HACL* and libcrux-sha2/hmac are verified alternatives (prior_work.md, libcrux page).
- Size: small cores, unsafe assembly/intrinsics paths.

### bcrypt, blowfish
- Password hashing compatible with Laravel.
- Spec: verify(p, hash(p)) is true; constant-time comparison; cost honoured; behaviour past 72 bytes is explicit.
- Verified: nothing found (search only).
- Size: small, plain.

### p256, ecdsa (0.14.0, 0.17.0)
- NIST P-256 signatures.
- Spec: matches FIPS 186; verify accepts exactly valid signatures; signing leaks no nonce by timing.
- Verified: nothing found for these crates; whether p256 uses fiat-generated arithmetic was not checked. libcrux-p256/ecdsa are alternatives.
- Size: several thousand over p256, primeorder, ecdsa (not counted).

### subtle, ctutils, zeroize
- Constant-time compare/select; wiping secrets.
- Spec: running time independent of secret values in the compiled binary; wipe is not optimised away. Both are promises about machine code, which source-level proofs miss.
- Verified: nothing found (search only).
- Size: a few hundred; zeroize uses unsafe.

### getrandom, rand (0.9.5, 0.10.4)
- Random bytes from the OS; generators for tokens and ids.
- Spec: buffer fully filled or an error; a forked or reseeded generator does not repeat output; range sampling is unbiased.
- Verified: nothing found (not searched).
- Size: getrandom small, unsafe OS calls; rand moderate, plain.

### backon (1.6.0 read; 1.7.0 wanted)
- Retry with backoff (used by redis).
- Spec: at most max_times retries; delays grow up to max_delay (plus jitter, so a delay can reach twice that); total sleep stays within total_delay.
- Verified: nothing found (backoff search).
- Size: 3.2k in all, exponential core about 150. Plain.

## Skipped
Macros and bindings only: aws-smithy-runtime-api-macros, inertia-laravel-rust-macros, tokio-macros, zeroize_derive, rustls-platform-verifier-android (Android), rustls-native-certs and platform-verifier (mostly OS certificate loading).

## Best small candidates
1. mysql_async pool (~900 lines): "every uncancelled waiter is served"; two suspected violations above. Against: slightly over size, and untested; a confirmed bug would need a fix before a proof.
2. hyper-util client pool (pool.rs, ~800 without tests): waiter liveness under cancellation. Against: the real guarantee spans client.rs too.
3. aws-smithy retry token bucket (~400): bounds plus "retries resume after successes". Against: shallow, and relaxed atomics and floats are awkward for Verus.
4. OpenTelemetry batch span processor (~500): every accepted span reaches the exporter, shutdown terminates. Against: needs assumptions on a user exporter that may hang.
5. hyper-util graceful shutdown (<200): shutdown eventually completes. Against: almost all of the work is in tokio's watch channel, which must be assumed or verified.
6. matchit router (tree.rs 878): most specific route wins, order-independent. Against: no liveness, no concurrency.
