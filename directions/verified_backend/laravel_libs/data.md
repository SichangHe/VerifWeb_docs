# Data libraries (agent-written, Dec 24)
How to read. "Code" = non-blank, non-comment lines under src/ (includes inline tests); "unsafe" = lines mentioning it. "Pulled by": "direct" is from names.txt; "via" is from dependency manifests (possibly optional). The use inside Laravel Rust is my guess from the name; I did not read its source.
Sources: cargo cache; missing crates were downloaded from static.crates.io to /tmp. Versions measured that differ: serde_json 1.0.157, uuid 1.30.0, jiff 1.0.3 (not 1.1.0), hashlink 0.11.1, lru 0.18.1, email_address 0.2.9, multer 3.1.0 (not 4.0.0-rc.1), num-bigint 0.4.8 (not 0.5.1).
Links: opened unless marked "(search result only)". Claims are the projects' own; no proof was re-run. "Nothing found" means one or two web searches, several crates per search, so it is weak evidence.
Repeated links: [CR] = https://github.com/nyuichi/rust-crate-proofs (Creusot, partial, on copies of published crates); [VT] = https://docs.rs/verilith-text/latest/verilith_text/ (Verus, a separate reimplementation).

## Encodings and web formats
### serde, serde_json
- Turn Rust values into JSON and back; direct (serde_json also via axum, reqwest). Requests, responses, queue payloads.
- Spec: every accepted text is RFC 8259 JSON and gives the value the grammar says; printing a value gives JSON that reads back equal (except non-finite floats, which print as null); deep nesting returns an error, not a stack overflow.
- Verified: nothing found for these crates. Separate reimplementation with a Verus-proved parser: https://docs.rs/verilith-json/latest/verilith_json/
- serde 11.5k (+serde_core 7.2k), serde_json 12.8k code; unsafe 2 / 13; plain.

### serde_urlencoded, form_urlencoded
- `a=1&b=x+y` to and from typed values; serde_urlencoded direct (also axum, reqwest), form_urlencoded via url and axum. Query strings and form posts.
- Spec: follows the WHATWG form format; a value containing `&` or `=` can never create an extra field (`{q:"a&admin=1"}` stays one field).
- Verified: nothing found for either crate (verilith-url proves URLSearchParams parse and serialize in its own code: https://docs.rs/verilith-url/latest/verilith_url/).
- 1.2k and 290 code; unsafe 0 / 2; plain.

### percent-encoding, urlencoding
- `%20` escaping; percent-encoding direct (also url, axum, reqwest), urlencoding indirect (puller not found).
- Spec: output uses only allowed bytes, and decode returns the input provided `%` is in the escaped set.
- Verified: percent-encoding partly, Verus: https://github.com/StellunaCitron/vpercent-encoding (iterator stepping unproved); also [CR] (table trusted). urlencoding: nothing found.
- 450 / 270 code; unsafe 4 / 3; plain.

### url, idna
- WHATWG URL parsing and international domain names; url direct (also reqwest), idna direct.
- Spec: parse agrees with the standard; re-parsing the printed URL gives the same URL; the host you check is the host later contacted.
- Verified: not these crates. Separate Verus reimplementations: https://docs.rs/verilith-url/latest/verilith_url/ and IDNA in [VT].
- 4.1k / 1.9k code; unsafe 1 / 16; plain.

### unicode-normalization, unicode-segmentation, stringprep
- Canonical Unicode forms, grapheme/word splitting, and SASLprep password preparation (stringprep: probably Postgres login, puller not checked). unicode-normalization and stringprep are indirect (likely via Postgres; not checked).
- Spec: normalizing twice equals once; equivalent strings get equal output; segments concatenate back to the input; prohibited characters are rejected.
- Verified: normalization only as a reimplementation [VT]. Segmentation, stringprep: nothing found.
- 24k (mostly tables) / 5.1k / 2.3k (about 440 of logic, rest tables); unsafe 5 / 0 / 0; plain.

### base64, base64-simd
- Bytes to text and back; base64 direct (also axum, reqwest, cookie); base64-simd indirect (puller not checked, likely AWS SDK).
- Spec: accepts only canonical text (so two strings never decode to the same token); never writes past the output buffer.
- Verified: base64 0.22.1 length arithmetic only [CR]. Reimplementations: [VT]; Kani-checked SIMD engine https://github.com/hacer-bark/base64-turbo (search result only). base64-simd itself: nothing found.
- 4.6k (0.22), 6.0k (0.23) / 1.3k code; unsafe 0, 48 / 39; plain.

### hex, data-encoding
- Base16 and general base-N codecs; hex direct, data-encoding via tungstenite.
- Spec: decode accepts exactly the valid strings and reports the first bad position.
- Verified: hex encode/decode loops [CR]. data-encoding: nothing found (not searched by name).
- 430 / 1.5k code; unsafe 0 / 6; plain.

### shlex
- Splits and quotes command lines like a POSIX shell; direct (also cc). Likely for running or printing commands.
- Spec: for any words without NUL, a POSIX shell reading `join(words)` gets exactly those words and runs nothing else; `$(rm x)` stays text. The shell model is the interesting part.
- Verified: nothing found. A Verus plan for other people's quoting code is still open: https://github.com/timmattison/tools/issues/734
- 530 code; unsafe 6; plain.

### cookie
- Parses, signs, encrypts cookies and tracks changes in a "jar"; direct (also reqwest). Sessions.
- Spec: applying the jar's delta (the Set-Cookie headers) to a browser that holds the original cookies leaves it holding what the jar shows; a tampered signed cookie reads as absent. E.g. add then remove a new cookie sends nothing.
- Verified: nothing found for this crate. https://github.com/clazel/browser says its own cookie parser is proved.
- 2.2k code (jar.rs 800 raw lines); unsafe 0; plain.

### dotenvy
- Loads `.env` files; direct. Configuration at start-up.
- Spec: `$VAR` expansion and quoting follow stated rules (single quotes never expand); existing environment variables are not overwritten by the non-override loader.
- Verified: nothing found (not searched by name).
- 1.0k code; unsafe 0; plain. Setting process environment variables is not thread-safe.

### email_address, mail-builder
- Check an address; build a MIME e-mail; both direct. Mail.
- Spec: no user-supplied subject or name can add a header or recipient (`"x\r\nBcc: e@x"` stays inside one header); a MIME boundary never occurs inside a part.
- Verified: nothing found.
- 1.4k / 4.8k code; unsafe 0; plain.

### multer
- Streaming parser for file uploads (multipart/form-data); direct (also axum).
- Spec: the fields returned do not depend on how the bytes were cut into network chunks; size limits hold; a truncated body is an error, never a short file. Liveness: if the body ends, every `next_field` call finishes.
- Observed: each poll pulls every ready chunk into the buffer, so memory is bounded only by the size limit, not by consumer speed (buffer.rs, poll_stream).
- Verified: nothing found. About 1.0k code; unsafe 0; async.

### minijinja
- Jinja-style templates; direct. Views and mail bodies.
- Spec: with HTML escaping on, data cannot create tags or attributes unless marked safe; rendering with a fuel limit stops. Liveness: a render with fuel enabled terminates.
- Verified: nothing found. 17k code; unsafe 34; plain.

## Search, text, numbers
### regex, regex-automata, aho-corasick
- Pattern and multi-string search; regex direct (routing rules/validation), the others under it.
- Spec: returns the leftmost match the pattern semantics define, all internal engines agree, and time is O(pattern x text).
- Verified: nothing found. 3.4k / 31k / 12k code; unsafe 2 / 55 / 227; plain (shared cache pool).

### memchr
- Fast byte and substring search; via axum, serde_json, multer.
- Spec: returns the first occurrence, same as the naive loop, with no out-of-bounds read.
- Verified: nothing found for the crate. 9.1k code; unsafe 333; plain (SIMD).

### encoding_rs, simdutf8
- Legacy charset decoding and fast UTF-8 checking; via multer, reqwest.
- Spec: decoding in chunks equals decoding at once; says "valid" exactly for valid UTF-8.
- Verified: nothing found for either. Separate Verus UTF-8 validator, not covering simdutf8 delegation: https://github.com/iainmcgin/smooth-utf8 ; also [VT].
- 131k (mostly tables) / 2.0k code; unsafe 180 / 135; plain.

### uuid, ulid
- Unique ids; both direct. Primary keys, job ids.
- Spec: parse accepts only the listed forms; ids from one monotonic generator strictly increase even if the clock steps back.
- Verified: uuid byte layout and version bits only [CR]. ulid: nothing found.
- 5.9k / 880 code (generator.rs 325 raw); unsafe 25 / 2; generator is `&mut`, so no concurrency inside.

### bigdecimal, num-bigint
- Exact decimals and big integers; direct. Money, database NUMERIC.
- Spec: results equal the mathematical result; where rounding happens (division) the precision and rounding rule are exactly as stated.
- Verified: nothing found for these. Separate Verus bigint: https://github.com/Phylliida/verus-bigint
- 12k / 7.9k code; unsafe 0 / 8; plain.

### itoa, ryu
- Fast number printing; via http, axum, serde_json, serde_urlencoded (serde_json 1.0.157 uses zmij for floats).
- Spec: output is the decimal form of the integer; for floats, the shortest text that reads back to the same bits.
- Verified: itoa formatting [CR] (one trusted conversion). ryu: nothing found for the Rust crate.
- 320 / 2.1k code; unsafe 16 / 27; plain.

### semver
- Version numbers and requirements; via rustc_version (build time only).
- Spec: precedence is a total order per SemVer 2.0; `matches` follows the pre-release rule.
- Verified: requirement matching [CR]; parsing not. 1.3k code; unsafe 47; plain.

## Time
### jiff, time, httpdate
- Dates and time zones (jiff direct; time via cookie) and HTTP date headers (httpdate via hyper, tower-http).
- Spec: civil-to-instant conversion follows the tz database, with a stated choice for skipped or repeated local times; httpdate accepts its three formats and rejects impossible dates.
- Verified: nothing found (search included "Kani/verified calendar arithmetic").
- 50k / 22k / 480 code; unsafe 79 / 272 / 0; plain.

### cronexpr
- Cron schedules with time zones; direct. Task scheduler.
- Spec: `find_next(t)` is the earliest instant after t that matches, including across daylight-saving changes; none is skipped or repeated. Liveness: it returns (a time or an error) for every expression, and a scheduler calling it repeatedly keeps advancing.
- Found by reading, not run: the search stops after 4 years, so `0 0 29 2 *` asked from March 2096 should error although 2104-02-29 matches (2100 is not leap).
- Verified: nothing found. 1.6k code total, matching in crontab.rs (770 raw); unsafe 0; plain.

## Containers and memory
### indexmap, hashbrown, hashlink, lru
- Hash maps; ordered; linked and least-recently-used. indexmap direct; hashbrown via indexmap; hashlink via rusqlite and lru via tracing-log (statement and log caches).
- Spec: behaves like a map (plus a list for order); LRU evicts exactly the least recently used key and never exceeds capacity; safe even if the user's Hash or Eq is wrong or panics.
- Verified: indexmap ordering only, hashbrown control-byte model only [CR]. lru has a folder in [CR] but I saw no statement of what is proved. hashlink: nothing found.
- 8.9k / 11k / 3.0k / 1.8k code; unsafe 12 / 449 / 78 / 87; plain.

### smallvec, tinyvec
- Vectors stored inline when short; via hyper, idna, rusqlite; tinyvec via unicode-normalization.
- Spec: behaves like Vec; every element dropped exactly once, even on panic.
- Verified: smallvec length-level facts only [CR]; tinyvec nothing found.
- 2.8k / 3.7k code; unsafe 80 / 0; plain.

### arcstr, either
- Cheap shared strings (puller not checked, likely redis); a two-case enum (via itertools).
- Spec: arcstr frees its buffer once, after the last clone. either: trivial.
- Verified: nothing found (not searched by name). 1.4k / 1.3k code; unsafe 44 / 2; arcstr is concurrent (atomic count).

### zerocopy, bumpalo
- Checked byte-to-struct casts (via ppv-lite86, uuid); arena allocator (via wasm-bindgen macros only, so not at run time).
- Spec: a cast succeeds only if size, alignment and bit pattern are valid; allocations never overlap and live until reset.
- Verified: zerocopy says it uses Kani, coverage not stated: https://docs.rs/zerocopy/latest/zerocopy/ . bumpalo: nothing found.
- 17k / 4.2k code; unsafe 538 / 186; plain.

## Compression, checksums, network, files
### flate2, miniz_oxide, adler2
- gzip/deflate; via backtrace and object (so perhaps only stack traces; HTTP use not checked).
- Spec: decoder matches RFC 1951 on every input, never panics, respects the output limit; streaming in any chunk sizes gives the same bytes. Liveness: each call makes progress or says it needs more input or space.
- Verified: adler2 checksum model on a simplified loop [CR]. miniz_oxide: nothing found; a Lean model of a different codec: https://github.com/dmytro-yemelianov/deflated/pull/1
- 5.0k / 5.2k / 220 code; unsafe 36 / 0 / 0; plain.

### crc32fast
- CRC-32; via flate2, object.
- Spec: equals the polynomial remainder for every chunking and CPU path.
- Verified: nothing found for it. Separate Verus CRC: https://docs.rs/verilith-checksum/latest/verilith_checksum/
- 1.7k code; unsafe 22; plain.

### ipnet
- IP ranges (CIDR); direct (also hyper-util). Trusted proxies.
- Spec: `contains` matches bit-prefix arithmetic; `aggregate` covers exactly the same addresses with the fewest blocks.
- Verified: prefix limits and constructors only, no address arithmetic [CR] (2.12.0).
- 2.3k code; unsafe 0; plain.

### walkdir
- Recursive directory listing; indirect per names.txt, puller not found.
- Spec: every entry of an unchanging tree is visited once. Liveness: the walk ends even with symlink loops.
- Verified: nothing found. 2.0k code; unsafe 0; plain.

### tempfile
- Temporary files, and a buffer that moves to disk when large; direct. Uploads.
- Spec: `SpooledTempFile` reads, writes and seeks like one file before and after moving to disk; a failed move loses no data; temp names are never shared with an existing file.
- Verified: nothing found. 1.3k code (spooled.rs 250 raw); unsafe 3; plain.

### cap-std
- File access confined to one directory; direct. File storage.
- Spec: no path or symlink, even one changed concurrently, reaches outside the opened directory.
- Verified: nothing found. 3.6k code, plus cap-primitives 8.5k (the resolver); unsafe 24 / 10; concurrency is with the file system.

Skipped (data tables, macros): the *_data and derive crates of these libraries.

## Best small candidates
1. cronexpr: "earliest matching time, across DST, and the search ends" (possible 4-year bug above). Against: needs a trusted model of jiff's time zones.
2. multer: chunking independence, truncation is an error, liveness. Against: about 1.0k code and async over `bytes` and trait objects, so above the size target unless only the state machine is proved.
3. shlex: a shell reads `join(words)` as exactly those words. Against: trusting the shell model is most of the claim.
4. cookie (CookieJar delta): browser state equals jar view. Against: small, sequential, and needs an invented browser model.
5. tempfile (SpooledTempFile): one file across the move to disk. Against: mostly forwarding to trusted OS calls.
6. ulid (Generator): strictly increasing ids despite clock steps, with explicit overflow. Against: about 30 lines of logic, maybe too easy.
