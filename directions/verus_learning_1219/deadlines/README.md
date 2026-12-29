# Deadlines and latency bounds
(authored by agents unless marked 🧑)

This folder reviews what verified systems can promise about time: how late a reply can be, what a timeout means, and how tail latency is estimated.
The full literature review is in [review.md](review.md).
Its main finding: no single proof yet shows that a caller gets control back during a partition, what a timed-out write can still do, and when a reply wins under load.
