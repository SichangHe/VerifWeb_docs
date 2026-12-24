//! When does tokio-util's `DelayQueue` serve an entry too late? See `../delay_queue.md`. Most cases use an invented clock.
use futures_util::StreamExt;
use std::time::Duration;
use tokio::time::{advance, Instant};
use tokio_util::time::DelayQueue;
const DAY: u64 = 86_400;
const ROUNDS: u32 = 100_000;

/// `put` puts "again" back after each time it was served. In which round comes "other"?
async fn run(name: &str, other: u64, step: Duration, real: bool, put: impl Fn(&mut DelayQueue<&'static str>, Instant, Instant)) {
    let mut q = DelayQueue::new();
    let start = Instant::now();
    q.insert_at("other", start + Duration::from_millis(other));
    q.insert_at("again", start + Duration::from_millis(5));
    for round in 1..=ROUNDS {
        let e = q.next().await.unwrap();
        if *e.get_ref() == "other" {
            return println!("{name}: other came in round {round}, {:?} late", (Instant::now() - start).saturating_sub(Duration::from_millis(other)));
        }
        let deadline = e.deadline();
        if real { std::thread::sleep(step) } else { advance(step).await }
        put(&mut q, deadline, start);
    }
    println!("{name}: other never came in {ROUNDS} rounds, {:?}", Instant::now() - start);
}

fn main() {
    let rt = |paused| tokio::runtime::Builder::new_current_thread().enable_all().start_paused(paused).build().unwrap();
    rt(true).block_on(async {
        for far in [false, true] {
            let mut q = DelayQueue::new();
            let start = Instant::now();
            q.insert("first", Duration::from_secs(1));
            q.next().await;
            if far { q.insert("far", Duration::from_millis((1 << 36) - 500)); }
            q.insert("20 days", Duration::from_secs(20 * DAY));
            q.next().await;
            println!("fault 1, far entry {far}: 20 days came after {} days", start.elapsed().as_secs() / DAY);
        }
        let ms = Duration::from_millis;
        run("fixed past time, other due at 5 ms too", 5, ms(1), false, |q, _, s| { q.insert_at("again", s); }).await;
        run("fixed past time, other due at 20 ms", 20, ms(1), false, |q, _, s| { q.insert_at("again", s); }).await;
        run("its own deadline again, other due at 20 ms", 20, ms(1), false, |q, d, _| { q.insert_at("again", d); }).await;
        run("deadline + 10 ms while 30 ms behind each time", 20, ms(30), false, |q, d, _| { q.insert_at("again", d + Duration::from_millis(10)); }).await;
        run("zero delay, invented clock", 20, ms(1), false, |q, _, _| { q.insert("again", Duration::ZERO); }).await;
    });
    rt(false).block_on(async {
        let us = Duration::from_micros;
        run("zero delay, real clock", 20, us(50), true, |q, _, _| { q.insert("again", Duration::ZERO); }).await;
        run("zero delay, real clock, no work between", 20, us(0), true, |q, _, _| { q.insert("again", Duration::ZERO); }).await;
        run("now, real clock", 20, us(50), true, |q, _, _| { q.insert_at("again", Instant::now()); }).await;
    });
}
