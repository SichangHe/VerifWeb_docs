# verilith audit
(authored by agents unless marked 🧑)

🧑 Human, Dec 9: "Investigate WTF is happening with verilith. Are they really formally verified? Is juliesaia really the author and why did they delete their GitHub"

## Are the proofs real? Yes, for the crates checked, but only relative to verilith's own specs and trusted base

Re-run on 2026-12-09 with Verus 0.2026.11.22.1ce6a59, the version the crates pin (`vstd = "=0.0.0-2026-11-22-0344"`), in an Ubuntu 24.04 container (host glibc 2.35 is too old for the Verus binary). The sources are the crates.io 0.1.0 releases.
- verilith-core: "351 verified, 0 errors"
- verilith-http: "367 verified, 0 errors"
- verilith-server: "353 verified, 0 errors" (README says 315; the README text may predate later proofs)
- verilith-tls: "465 verified, 0 errors"
- dependencies checked on the way, all "0 errors": simd 493, h2/h3/hpack/text 135–729 each, x509 262, sha2 459
- wall time 1–4 min per crate on 4 cores

Mutation check, so we know the proofs are not vacuous: two one-character bugs in verilith-http's `parse.rs` both fail verification.
- `target_char`: `c > 0x20` → `c >= 0x20` (lets a space into the request target) → "error: postcondition not satisfied"
- `TCHAR_TABLE`: mark `:` as a token character → "error: assertion failed"

Trust, counted over all 38 crates (596k lines of Rust; 534 of the 882 files contain `verus!`):
- no `assume(` or `admit(`
- 740 `external_body` (413 in verilith-simd), 288 `assume_specification`
- in http/server/tls there is at most one `external_body` each; the trusted parts there are whole plain-Rust files outside `verus!`, listed in each crate's TRUST.md (event loop, syscalls, HTTP/2 and HTTP/3 glue, aws-lc crypto)
- verilith-xml's public `parse` API is `#[cfg(not(verus_keep_ghost))]`, so it is not verified

Not checked:
- whether the `spec.rs` files match the RFCs; this is the main remaining risk, since an agent wrote both code and spec
- the other 30 crates
- that the shipped build equals the verified code: `#[cfg(verus_only)]` appears 484 times; the ones I sampled only gate lemma imports

## Who wrote it

From a web-search agent; quotes came through search snippets, full notes in `/ssd1/sichangheagent/verilith_archive/provenance_search.md`.
- crates.io owner: name "Julie Saia", login `ghost_449303`, i.e. a deleted GitHub account (inference), same avatar id 76669473 as github.com/juliesaia
- juliesaia's archived GitHub page (2026-09-23): "Building @ Notion, prev at Vendora (YC 23), Roblox, Figma"; 28 web/TypeScript repos, no Rust or Verus
- verilith PRs #184–#264 (Nov 27–30): "Requested by Julie · project thread", branches `claude/project-thread-*`
- inference: Claude agents wrote it, directed by Julie
- why deleted: unknown; no statement or discussion found
