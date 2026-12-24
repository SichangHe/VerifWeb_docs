//! Two ways in which an entry of tokio-util's `DelayQueue` is not served in time. The clock is an invented one, so this takes no time.
use futures_util::StreamExt;
use std::time::Duration;
use tokio::time::{advance, sleep, Instant};
use tokio_util::time::DelayQueue;

const DAY: u64 = 86_400;

/// An entry 2.2 years away hides one that is 20 days away.
async fn hidden(with_far: bool) {
    let mut queue = DelayQueue::new();
    let start = Instant::now();
    // The queue's own clock moves only when it serves something.
    queue.insert("first", Duration::from_secs(1));
    queue.next().await;
    if with_far {
        queue.insert("2.2 years", Duration::from_millis((1 << 36) - 500));
    }
    queue.insert("20 days", Duration::from_secs(20 * DAY));
    let served = queue.next().await.unwrap().into_inner();
    println!("with a far entry: {with_far}. Served next: {served:?}, after {} days", start.elapsed().as_secs() / DAY);
}

/// A job that is put back at once with a time that is over hides another one whose time is over too.
async fn starved() {
    let mut queue = DelayQueue::new();
    let start = Instant::now();
    queue.insert_at("once", start);
    queue.insert_at("again and again", start);
    for round in 1..=100_000 {
        let served = queue.next().await.unwrap().into_inner();
        if served == "once" {
            println!("\"once\" was served in round {round}");
            return;
        }
        queue.insert_at(served, start);
        advance(Duration::from_millis(1)).await;
    }
    println!("\"once\" was not served in 100000 rounds");
}

#[tokio::main(flavor = "current_thread", start_paused = true)]
async fn main() {
    hidden(false).await;
    hidden(true).await;
    starved().await;
    // Tokio's own sleep, for comparison.
    let start = Instant::now();
    sleep(Duration::from_secs(1)).await;
    let far = tokio::spawn(sleep(Duration::from_millis((1 << 36) - 500)));
    tokio::task::yield_now().await;
    sleep(Duration::from_secs(20 * DAY)).await;
    println!("Tokio's sleep of 20 days beside one of 2.2 years took {} days", start.elapsed().as_secs() / DAY);
    far.abort();
}
