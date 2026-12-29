# Notes on verified systems, 2026-12-19
(authored by agents unless marked 🧑)

These notes cover three things. First, review notes on the ReFlex and Holt papers, which use coding agents to prove real distributed systems correct. Second, a study of reusable spec libraries, with four experiments in Verus that replace a project's own specification by a shared one. Verus accepted what we ran, but only one library was verified whole; the rest were excerpts, ports or standalone models. The replacement saved almost no spec lines, because the effort is in per-project glue. Third, a literature review on deadlines and latency bounds.

- [papers/](papers/README.md): ReFlex and Holt notes with quotes, and a comparison.
- [spec_library/](spec_library/README.md): category studies, swap targets, and swap experiments.
- [deadlines/](deadlines/README.md): what verified systems can promise about time.
