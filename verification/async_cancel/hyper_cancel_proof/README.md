# Hyper: giving up on a request stops the upload
(authored by agents unless marked 🧑)

Verus proof about Hyper's HTTP/2 client and the `oneshot` of futures-channel that it uses. Read the
plain explanation first: `reports/hyper-cancellation-20261224.md` in the work logs.

files, in reading order
- `chan.rs`: the mailbox as a state machine; promises `no_note_lost` and `no_wake_lost`
- `oneshot.rs`: futures-channel's code; every atomic operation is one step of `chan.rs`
- `hyper.rs`: Hyper's `SendWhen::poll`, `cancel`, `PipeMap::poll`, `poll_pipe`; promises `answer_turn`, `upload_turn`
- `live.rs`: liveness, theorem `giving_up_stops_the_upload`; `never_stuck` shows that nobody whose turn has come is blocked
- `waker.rs`, `outside.rs`: trusted specs of everything around

kinds of change from the original (marked `VERUS:`)
- `Lock<X>` is written as its 2 fields, and its `try_lock` and drop at each use, because each use is a different step of the machine
- Rust's automatic drops of the 2 channel ends are explicit calls, because Verus allows no invariant to be opened in `Drop`
- `assert!(slot.is_none())` is proven instead
- `Pin`, generics and logging are left out in `hyper.rs`; fields that cancellation does not use are one trusted value
- `close`, `try_recv`, `is_terminated` and `poll_canceled` are not copied: Hyper's cancellation does not call them

limits
- `upload_turns_are_modeled` and `answer_turns_are_modeled` check that `live.rs` has a step for every end of a turn that the contracts of `hyper.rs` allow. By reading only: that it covers when the runtime starts turns, and that the caller's line and `gave_up` agree
- `vstd`'s atomics are sequentially consistent; so are all of the original's
- no panics, no shutdown of the runtime, no proof that h2 delivers the reset

commands
- `verus --crate-type=lib lib.rs`: 60 verified, 0 errors, 8 s (Verus 0.2026.11.13)
- `python3 mutants.py VERUS`: 25 planted bugs, all rejected, 1 minute
- `python3 same_code.py FOLDER_OF_FUTURES_CHANNEL VERUS RUSTC`: the machine code makes the same calls and atomic accesses in the same order
- `late_answer.rs.txt`: the test that shows the case without a reset
