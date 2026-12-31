# Code of others in this repository
(authored by agents unless marked 🧑)

The [license](LICENSE) of this repository covers our own text and code only. The files below contain code of others, which keeps its own license.

- [IronCalc](https://github.com/ironcalc/IronCalc), commit 58279a3b: MIT or Apache-2.0. Its [MIT license](third_party_licenses/IronCalc-MIT.txt). We changed the code; the patches show how.
    - `.patch` files in `directions/memory_wasm/` under `equiv_test/`, `sheet_app/` and `sheet_app_small/`
    - quoted lines in `directions/memory_wasm/sheet_app_small/difftest/sorted_paste.py`
- [quinn](https://github.com/quinn-rs/quinn), commits c7b46a96 and de0f03ba: MIT or Apache-2.0. Its [MIT license](third_party_licenses/quinn-MIT.txt). We added Verus annotations and removed tracing.
    - `fixed.rs` and `buggy.rs` in `verification/bounded_memory/`, between the lines `BEGIN UPSTREAM` and `END UPSTREAM`
- [openraft](https://github.com/databendlabs/openraft), commit 7628ad40, and [quorum-set](https://github.com/drmingdrmer/quorum-set) 0.6.0: MIT or Apache-2.0. Their MIT licenses: [openraft](third_party_licenses/openraft-MIT.txt), [quorum-set](third_party_licenses/quorum-set-MIT.txt). Rewritten by hand for Verus.
    - `quorum.rs` and `quorum_mut.rs` in `verification/raft_membership/`
- [Tokio](https://github.com/tokio-rs/tokio), mostly commit fc0d151: [MIT](third_party_licenses/Tokio-MIT.txt). In `verification/async_cancel/`:
    - `batch_semaphore.rs` and `clients.rs` in `semaphore_proof/`: copies adapted for Verus; the `mutate*.py` there quote lines
    - patches in `real_tokio/`; `base-regression.patch` is Tokio's own commit f7c181c
- [Hyper](https://github.com/hyperium/hyper), commit c8161f43: [MIT](third_party_licenses/Hyper-MIT.txt). In `verification/async_cancel/`:
    - `hyper_cancel_proof/hyper.rs`: a copy adapted for Verus
    - `real_hyper/base-regression.patch`: Hyper's own test for #4040
- [futures-channel](https://github.com/rust-lang/futures-rs) 0.3.31: MIT or Apache-2.0. Its [MIT license](third_party_licenses/futures-rs-MIT.txt).
    - `verification/async_cancel/hyper_cancel_proof/oneshot.rs`: a copy adapted for Verus
- [Pingora](https://github.com/cloudflare/pingora), commit cdf55a0, Copyright 2026 Cloudflare, Inc.: [Apache-2.0](third_party_licenses/Pingora-Apache-2.0.txt). In `verification/async_cancel/`:
    - `lock.rs` and `gate.rs` in `pingora_lock_proof/`: copies that we changed for Verus
    - `real_pingora/base-regression.patch`: the test of pull request [#1037](https://github.com/cloudflare/pingora/pull/1037), by its author
- [Verus](https://github.com/verus-lang/verus), [MIT](third_party_licenses/Verus-MIT.txt), and [Lion](https://github.com/stonysystems/lion), [MIT](third_party_licenses/Lion-MIT.txt): short excerpts in `UPSTREAM.md`, `REPORT.md` and `LION.md` of `verification/async_cancel/`
- Checkers and tests in `verification/async_cancel/` quote short pieces of compiler output of Pingora, Hyper and Tokio, under the same licenses.
