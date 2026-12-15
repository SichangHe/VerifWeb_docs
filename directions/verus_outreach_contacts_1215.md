# Contacts and related work (searched 2026-12-15)

## 1. "Modular Responsiveness Verification of Rust Async Runtimes" (arXiv 2610.09198, ESOP 2027)
Sources: https://arxiv.org/abs/2610.09198 ; PDF https://arxiv.org/pdf/2610.09198 (also https://www.cs.ubc.ca/~alexsumm/lib/exe/fetch.php?media=lietal27.pdf)
- Yanze Li: homepage https://liyz.pl/ . The page shows his email obfuscated as "xy@cs.ubc.ca" with "yanze li" as the label, so the address is probably yanze@cs.ubc.ca. I read the obfuscated form and did not confirm the address. A second address is shown as "(\lambda x.\lambda y. xy@gmail.com) liyz unique", which probably means liyzunique@gmail.com (unconfirmed).
- Ivan Beschastnikh: homepage https://www.cs.ubc.ca/~bestchai/ ; email bestchai@cs.ubc.ca (printed on that page).
- Alexander J. Summers: homepage https://www.cs.ubc.ca/~alexsumm/ ; email alex.summers@ubc.ca (a web search reported it from his UBC profile; I did not open that page myself).

Multi-threaded or follow-up plans: the paper never says "multi-threaded" and does not announce a multi-threaded follow-up. A search of the PDF text found no "multithread", "work-stealing" or "follow-up". Section 7 "Limitations and Future Work" is the closest. The extracted PDF text had its spaces stripped, so the quotes below are re-spaced:
- "Real-world async runtime implementations such as tokio use weaker atomic memory accesses for high performance; so far, we have not seen examples in which extra observable behaviors could result, but our technique is not checking this formally when such primitives are used; adding such checks directly to our analyses in a way that matches the idioms used in this kind of code might be possible in the future."
- "We plan to investigate scalable approaches to close this gap or reduce the chance of errors in the user's modelling, by integrating other complementary static or dynamic analysis techniques."
- "Lifting our technique to stronger responsiveness properties (given some reasonable timing model) and/or trying to infer such guarantees would be interesting future work."
- The paper also lists a "wake-one primitive ... for single-permit synchronization idioms (e.g., tokio's Mutex, Semaphore)" as a known gap in the model.
- The paper says the analyses were used on "several key components of multiple Rust async runtime implementations" (abstract). It verifies pollables and reactors and treats the scheduler as trusted. I did not confirm whether the schedulers are multi-threaded.

## 2. UIUC paper using Verus (around 2026)
- "Welder: Compositional Liveness Verification of Cluster Control Planes", SOSP 2026. DOI https://doi.org/10.1145/3830418.3843868 ; PDF https://www.wisdom.weizmann.ac.il/~padon/welder-sosp2026.pdf (I could not fetch the PDF: the first attempt hit a connection reset and the curl download failed).
- Authors, as given by a search summary (not read from the PDF): Zhizhen Cathy Cai, Nikhil Date, Jiawei Tyler Gu, Tianyin Xu (UIUC); Cody Rivera, Tej Chajed (UW-Madison); Oded Padon (Weizmann); Xudong Sun (Toronto).
- That Welder uses Verus: unconfirmed. Only indirect evidence: it follows Anvil (OSDI 2024), and Chajed and Padon co-authored Verus.
- Emails:
  - Tianyin Xu, from https://tianyin.github.io/ : "tyxu at illinois dot edu".
  - Xudong Sun, from https://xudongs.com/ : xudong.sun@utoronto.ca.
  - Zhizhen Cai, https://cathy-cai.page/ : the email is hidden by Cloudflare protection, so unconfirmed.
  - Tej Chajed, https://www.chajed.io/ : also hidden, so unconfirmed. His page now says he is at Google DeepMind.
  - Date, Gu, Rivera, Padon: unconfirmed.

## 3. Other work on verifying async Rust runtimes
- "Lion: Modular Verification of Async Runtime Liveness" (Zhou, Zhang, Chowdhury, Mu), https://dl.acm.org/doi/pdf/10.1145/3830418.3843879 (SOSP 2026 DOI prefix). Verified in Verus, per a search summary. The summary says the verified core is single-threaded, so it is not a multi-threaded runtime. I could not fetch the PDF (HTTP 403). Author affiliations and emails: unconfirmed.
- I found no work that verifies a multi-threaded Tokio-like runtime: unconfirmed that none exists, since I ran only a few searches.
