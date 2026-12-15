# Verus outreach drafts, Dec 15 2026
(authored by agents unless marked 🧑)

Status: drafts only; nothing sent. The human has not yet said who counts as "other Verus people" or what to ask, so these are guesses.
Contacts and sources: Yanze Li https://liyz.pl/ (email unconfirmed); Beschastnikh bestchai@cs.ubc.ca; Summers alex.summers@ubc.ca (unconfirmed); Tianyin Xu tyxu@illinois.edu; Xudong Sun xudong.sun@utoronto.ca. It is unconfirmed whether Welder uses Verus.

## Draft A: UBC, async runtime responsiveness (ESOP 2027, arXiv 2610.09198)

To: Yanze Li (yanze@cs.ubc.ca, unconfirmed)
Cc: bestchai@cs.ubc.ca, alex.summers@ubc.ca
Subject: Multi-threaded async runtime verification?

Hi Yanze,

I'm Steven Hé, a PhD student at USC working on verifying async Rust systems. I enjoyed "Modular Responsiveness Verification of Rust Async Runtimes".

Section 7 lists weak-memory checks and a wake-one primitive for Tokio's Mutex and Semaphore as future work. Are you planning to go further, toward verifying a multi-threaded, work-stealing runtime such as Tokio's? We are considering that direction, building on Lion and Verus. If it overlaps with your plans, we would rather collaborate than duplicate effort. Would you be up for a short call?

Thanks,
Steven

## Draft B: UIUC, Welder (SOSP 2026)

To: tyxu@illinois.edu
Cc: xudong.sun@utoronto.ca
Subject: Liveness verification beyond control planes?

Hi Tianyin and Xudong,

I'm Steven Hé, a PhD student at USC working on verifying async Rust systems with Verus. Welder's compositional liveness verification is close to what we need: end-to-end liveness for async Rust runtimes and the services built on them.

Could we have a short call? We would like to learn what worked and what did not when you verified liveness for existing implementations, and whether you plan to extend the approach beyond cluster control planes.

Thanks,
Steven
