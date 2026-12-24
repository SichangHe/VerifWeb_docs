//! Two suspected bugs of the connection pool, against a stand-in server that says OK to everything.
use mysql_async::{Conn, OptsBuilder, Pool, PoolConstraints, PoolOpts};
use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UnixListener};
use tokio::time::{sleep, timeout};

async fn send<S: AsyncWriteExt + Unpin>(s: &mut S, seq: u8, body: &[u8]) -> std::io::Result<()> {
    let n = body.len() as u32;
    let mut p = vec![n as u8, (n >> 8) as u8, (n >> 16) as u8, seq];
    p.extend_from_slice(body);
    s.write_all(&p).await
}

async fn serve<S: AsyncReadExt + AsyncWriteExt + Unpin>(mut s: S) -> std::io::Result<()> {
    // protocol 4.1, plugin auth, secure connection, transactions
    let caps: u32 = 0x1 | 0x8 | 0x200 | 0x2000 | 0x8000 | 0x80000;
    let mut hello = vec![10];
    hello.extend_from_slice(b"8.0.0\0");
    hello.extend_from_slice(&[1, 0, 0, 0]);
    hello.extend_from_slice(b"12345678\0");
    hello.extend_from_slice(&(caps as u16).to_le_bytes());
    hello.extend_from_slice(&[45, 2, 0]);
    hello.extend_from_slice(&((caps >> 16) as u16).to_le_bytes());
    hello.push(21);
    hello.extend_from_slice(&[0; 10]);
    hello.extend_from_slice(b"123456789012\0mysql_native_password\0");
    send(&mut s, 0, &hello).await?;
    loop {
        let mut head = [0; 4];
        s.read_exact(&mut head).await?;
        let mut body = vec![0; head[0] as usize | (head[1] as usize) << 8 | (head[2] as usize) << 16];
        s.read_exact(&mut body).await?;
        send(&mut s, head[3] + 1, &[0, 0, 0, 2, 0, 0, 0]).await?;
    }
}

#[derive(Default)]
struct Count(AtomicUsize);
impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, SeqCst);
    }
}

async fn pool(port: u16) -> Pool {
    let one = PoolOpts::default().with_constraints(PoolConstraints::new(1, 1).unwrap());
    Pool::new(OptsBuilder::default().ip_or_hostname("127.0.0.1").tcp_port(port).user(Some("u"))
        .prefer_socket(false).max_allowed_packet(Some(1 << 20)).wait_timeout(Some(28800)).pool_opts(one))
}

/// A and B wait for the only connection. It comes back, A is woken, and gives up before it runs (or not).
async fn lost_wake(port: u16, a_gives_up_after_wake: bool) {
    let pool = pool(port).await;
    let held: Conn = pool.get_conn().await.unwrap();
    let (wa, wb) = (Arc::new(Count::default()), Arc::new(Count::default()));
    let mut a = Box::pin(pool.get_conn());
    let mut b = pin!(pool.get_conn());
    assert!(a.as_mut().poll(&mut Context::from_waker(&Waker::from(wa.clone()))).is_pending());
    assert!(b.as_mut().poll(&mut Context::from_waker(&Waker::from(wb.clone()))).is_pending());
    if !a_gives_up_after_wake {
        drop(a);
        drop(held);
    } else {
        drop(held);
        while wa.0.load(SeqCst) == 0 {
            sleep(Duration::from_millis(1)).await;
        }
        drop(a);
    }
    sleep(Duration::from_secs(3)).await;
    println!("  B woken {} times within 3 s; idle connections {}", wb.0.load(SeqCst), pool.metrics().connections_in_pool.load(SeqCst));
    let new = timeout(Duration::from_secs(3), pool.get_conn()).await;
    println!("  a new caller gets a connection within 3 s: {}", new.is_ok());
}

/// The same with ordinary tasks only: A is aborted at the moment when the connection comes back.
async fn lost_wake_tasks(port: u16) -> bool {
    let pool = pool(port).await;
    let held = pool.get_conn().await.unwrap();
    let p = pool.clone();
    let a = tokio::spawn(async move { p.get_conn().await.map(|_| ()) });
    sleep(Duration::from_millis(1)).await;
    let p = pool.clone();
    let b = tokio::spawn(async move { p.get_conn().await.map(|_| ()) });
    sleep(Duration::from_millis(1)).await;
    drop(held);
    for _ in 0..fastrand() % 60 {
        tokio::task::yield_now().await;
    }
    a.abort();
    timeout(Duration::from_secs(2), b).await.is_err()
}

fn fastrand() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().subsec_nanos() / 7
}

/// Is a `get_conn` that finds an idle connection ever pending while it checks it? Then drop it there.
async fn leak(port: u16, socket: Option<&str>) {
    let mut pool = pool(port).await;
    if let Some(path) = socket {
        let one = PoolOpts::default().with_constraints(PoolConstraints::new(1, 1).unwrap());
        pool = Pool::new(OptsBuilder::default().socket(Some(path)).user(Some("u")).max_allowed_packet(Some(1 << 20)).wait_timeout(Some(28800)).pool_opts(one));
    }
    drop(pool.get_conn().await.unwrap());
    sleep(Duration::from_millis(100)).await;
    println!("  idle connections before: {}", pool.metrics().connections_in_pool.load(SeqCst));
    // use up the budget that Tokio gives a task per turn, so that the check has to pause
    let p = pool.clone();
    let paused = tokio::spawn(async move {
        while tokio::task::coop::has_budget_remaining() {
            tokio::task::coop::consume_budget().await;
        }
        let mut f = Box::pin(p.get_conn());
        futures::poll!(f.as_mut()).is_pending()
    }).await.unwrap();
    println!("  paused inside the check, then dropped: {paused}");
    let new = timeout(Duration::from_secs(3), pool.get_conn()).await;
    println!("  a new caller gets a connection within 3 s: {}", new.is_ok());
}

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((s, _)) = listener.accept().await {
            tokio::spawn(serve(s));
        }
    });
    println!("control: A gives up before the connection comes back");
    lost_wake(port, false).await;
    println!("suspected bug 2: A gives up after it was woken");
    lost_wake(port, true).await;
    println!("suspected bug 1: a caller gives up while it checks an idle connection");
    leak(port, None).await;
    println!("the same over a Unix socket");
    let path = std::env::temp_dir().join(format!("vlvb-{}", std::process::id()));
    let l = UnixListener::bind(&path).unwrap();
    tokio::spawn(async move {
        while let Ok((s, _)) = l.accept().await {
            tokio::spawn(serve(s));
        }
    });
    leak(port, path.to_str()).await;
    std::fs::remove_file(&path).unwrap();
    let mut stuck = 0;
    for _ in 0..20 {
        let runs = futures::future::join_all((0..50).map(|_| lost_wake_tasks(port))).await;
        stuck += runs.into_iter().filter(|x| *x).count();
    }
    println!("ordinary tasks, A aborted at a random moment: B stuck in {stuck} of 1000 runs");
    let _: Poll<()> = Poll::Pending;
}
