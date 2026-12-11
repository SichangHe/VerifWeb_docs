# Memo: chat with Ti Zhou (Lion first author), Dec 9 2026
(authored by agents unless marked 🧑)

source: Steven's recap of a call with Ti Zhou, first author of Lion (verified async Rust runtime in Verus, SOSP 2026); recalled, not verbatim

takeaways
- map existing implementations to specs, not specs to new implementations
- verifying parts of, or swapping verified parts into, existing systems is a promising direction
- LLM-written specs and LLM rewrites into Verus are unchecked; checking them is an open reliability problem
- Verus adoption in industry is growing, Amazon especially

what makes FV papers land at OSDI/SOSP, per Ti
- reviewers must not be able to solve your problem in ~10 min
    - if they can't: likely ≥4; if they can: at best 3
    - Lion example: a reviewer had not thought of how to solve the mismatch with state-machine refinement
- the problem set matters too

direction: implementation → spec
- you can prove anything if you pick the spec and APIs yourself, but nobody would use it
- hard part: mapping existing implementations to specs
- Lion's case: classic state-machine refinement assumes a linear loop; does not fit a Tokio-compatible async runtime
    - Lion paper's answer (https://coladog.github.io/assets/lion-sosp26.pdf, §3–4): an append-only event log, not a state machine
        - "Our key insight is that in a single-threaded runtime, execution forms a deterministic sequence of events. We model this sequence as an append-only logical event log, so that “event 𝐴 at index 𝑖 eventually leads to event 𝐵” becomes ∃ 𝑗 > 𝑖. 𝐿[ 𝑗] = 𝐵"
        - modules linked by "async contracts"; "contract chaining" gives end-to-end liveness
    - inference: the single-threaded insight is likely why a multi-threaded Lion is hard
- Ti suspects the method extends to other layers we verify; named none
- Ti, as recalled: "Things that would be interesting would be to make existing implementation work with verified parts"
    - no specific targets named

open problems in industrial Verus use, per Ti
- companies ask LLMs to write specs for existing code, then trust them: ~no guarantee
    - Ti, as recalled: "It has to be programmatically checked somehow that that thing would match the implementation"
- Verus lacks much Rust that production code uses
    - Steven's guess: traits, macros
- so porting needs heavy rewriting, also unchecked
    - no checking method named

multi-threaded Lion
- Ti has no plan to build it
- Ti knows of 2 others interested; neither seemed to get far
- related: Yanze Li, Ivan Beschastnikh, Alexander J. Summers (UBC), "Modular Responsiveness Verification of Rust Async Runtimes", ESOP 2027, https://arxiv.org/abs/2610.09198
    - "Independently of our work, Zhou et al. [30] developed Lion"
- also mentioned: a UIUC Verus paper; not identified
    - guess: Welder (SOSP 2026, Tianyin Xu's group); unconfirmed
