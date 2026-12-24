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
- where the code drops an end of the channel early, the drop is an explicit call, because Verus allows no invariant to be opened in `Drop`. The drops at the end of a task are not written: only `live.rs` has these steps
- `assert!(slot.is_none())` is proven instead
- `poll_pipe` hands a finished pipe back to its caller instead of dropping it, so that the contract can speak of it
- proof only, nothing of it runs: dropping the receiver gives back its ghost token, and `Callback::send` gives a receipt
- `Pin`, generics and logging are left out in `hyper.rs`; fields that cancellation does not use are one trusted value
- `close`, `try_recv`, `is_terminated` and `poll_canceled` are not copied: Hyper's cancellation does not call them

limits
- `upload_turns_are_modeled` and `answer_turns_are_modeled` compare the ends of a turn that the contracts of `hyper.rs` allow with the steps of `live.rs`. 2 of their arms test nothing: a sleeping answer task and an upload task that sends the body have a step for any contract. By reading only: that the model covers when the runtime starts turns, and that the caller's line and `gave_up` agree
- the contracts ask that a turn which sleeps has polled what it waits for, and that the answer is handed to the caller. They say nothing of how much of the body is sent, or in what order things happen within a turn
- `outside.rs` is believed, among others: a `poll` that returns `Pending` will wake the task (answer, body, caller); `send_reset` keeps the first reason, as h2 does, and `send` does what it says
- where `poll_pipe` starts no upload (no body left, or `CONNECT`), its contract does not say that the stream is left alone: a copy that resets it there is accepted
- a promise holds only if the function returns, and nothing says how soon. A blocking call that the proof does not know, or a function that must panic, makes everything after it count as proven
- `vstd`'s atomics are sequentially consistent; so are all of the original's
- no panics, no shutdown of the runtime, no proof that h2 delivers the reset

commands
- `verus --crate-type=lib lib.rs`: 59 verified, 0 errors (Verus 0.2026.12.20)
- `python3 mutants.py VERUS`: 44 planted bugs, all rejected, about 1 minute. It also refuses new `external`, `assume`, `admit`, `axiom`, switched-off termination checks, `cfg`, `debug_assert`, `macro_rules`, `include!` and code outside `verus!`, which Verus itself accepts or does not see
- `python3 same_code.py FOLDER_OF_FUTURES_CHANNEL VERUS RUSTC`: the machine code makes the same calls and atomic accesses in the same order
- `late_answer.rs.txt`: the test that shows the case without a reset
