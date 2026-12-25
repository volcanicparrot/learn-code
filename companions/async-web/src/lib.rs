//! Executed examples behind Units 5, 6, 14 and 18 (async, web, auth, mmap).
//! Versions pinned in Cargo.toml: tokio 1.55, futures 0.3.34, axum 0.8.9,
//! tower 0.5.3, argon2 0.5, rand_core 0.6, memmap2 0.9.12.

use std::time::Duration;

use futures::StreamExt as _; // next().await on streams (6.11)
use tokio::sync::mpsc; // bounded channel (5.10/5.11 family)

// ---- 5.9/5.10: executors, join!, select!, timeout, spawn ------------------

/// `tokio::join!` awaits both concurrently (5.10). Returns (1, 2) always.
pub async fn join_pair() -> (i32, i32) {
    tokio::join!(async { 1 }, async { 2 })
}

/// `tokio::select!`: first finisher wins, the rest are dropped (5.10).
/// A 1 ms sleep vs a 60 s sleep -> always "timed out" first.
pub async fn select_first() -> &'static str {
    tokio::select! {
        _ = tokio::time::sleep(Duration::from_millis(1)) => "timed out",
        _ = tokio::time::sleep(Duration::from_secs(60)) => "slow branch",
    }
}

/// `tokio::time::timeout` yields `Elapsed` on expiry (5.10 Try it).
/// Returns true when the future finished within `d`.
pub async fn finishes_within<F: std::future::Future>(d: Duration, fut: F) -> bool {
    match tokio::time::timeout(d, fut).await {
        Ok(_) => true,
        Err(_elapsed) => false,
    }
}

/// `tokio::spawn` needs a `Send` future — `std::sync::MutexGuard` held
/// across `.await` is `!Send` and rejected (5.11). Owned data is fine.
pub async fn spawn_double(n: i64) -> i64 {
    tokio::spawn(async move { n * 2 })
        .await
        .expect("spawned task panicked")
}

/// Bounded mpsc: producer -> consumer, `None` ends the stream.
pub async fn channel_sum(values: Vec<i64>) -> i64 {
    let (tx, mut rx) = mpsc::channel::<i64>(4);
    let producer = tokio::spawn(async move {
        for v in values {
            let _ = tx.send(v).await;
        }
    });
    let mut total = 0;
    while let Some(v) = rx.recv().await {
        total += v;
    }
    let _ = producer.await;
    total
}

// ---- 6.11: Stream (no stable std Stream trait) ----------------------------

/// `futures::stream::iter` + `StreamExt::next` (6.11 shape, now executed).
pub async fn stream_sum(values: &[i64]) -> i64 {
    let mut s = futures::stream::iter(values.iter().copied());
    let mut total = 0;
    while let Some(n) = s.next().await {
        total += n;
    }
    total
}

// ---- 14.4: axum Router + extractors ---------------------------------------

use axum::{Json, Router, extract::Path, routing::get};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct User {
    pub id: i64,
    pub name: String,
}

async fn health() -> &'static str {
    "ok"
}

async fn user_by_id(Path(id): Path<i64>) -> Json<User> {
    Json(User {
        id,
        name: format!("user {id}"),
    })
}

pub fn build_app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/users/{id}", get(user_by_id))
}

// ---- 14.6: argon2 password hashing -----------------------------------------

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};

/// Salted, memory-hard hash in PHC string format (never plaintext).
pub fn hash_pw(pw: &str) -> String {
    let salt = SaltString::generate(&mut rand_core::OsRng);
    argon2::Argon2::default()
        .hash_password(pw.as_bytes(), &salt)
        .expect("argon2 hashing valid params does not fail")
        .to_string()
}

pub fn verify_pw(pw: &str, stored: &str) -> bool {
    match PasswordHash::new(stored) {
        Ok(parsed) => argon2::Argon2::default()
            .verify_password(pw.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

// ---- 14.7/18.x: memmap2 -----------------------------------------------------

/// Count `ERR` triples (windows of 3 bytes) via a read-only mmap.
/// SAFETY (invariant): the file is opened read-only and not modified
/// while the map lives; the map borrows the file handle for this call.
pub fn count_err_triples(path: &std::path::Path) -> std::io::Result<usize> {
    let file = std::fs::File::open(path)?;
    // SAFETY: see doc invariant above — read-only file, no concurrent writer.
    let map = unsafe { memmap2::Mmap::map(&file)? };
    Ok(map.windows(3).filter(|w| *w == b"ERR").count())
}

// ---- 12.10: TCP echo server -------------------------------------------------

/// Accept loop + per-connection spawned echo task (12.10), run until the
/// task is aborted/dropped. Each line is echoed back prefixed `echo: `.
pub async fn run_echo_server(listener: tokio::net::TcpListener) -> std::io::Result<()> {
    loop {
        let (mut sock, _peer) = listener.accept().await?;
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
            let (rd, mut wr) = sock.split();
            let mut lines = BufReader::new(rd).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if wr
                    .write_all(format!("echo: {line}\n").as_bytes())
                    .await
                    .is_err()
                {
                    break;
                }
            }
        });
    }
}

// ---- 5.9/12.9: reqwest client (rustls, needs C compiler for `ring`) -------

/// GET `url` and return the body text (5.9 shape, executed against a
/// local axum server in tests — no external network).
pub async fn fetch_text(url: &str) -> Result<String, reqwest::Error> {
    reqwest::get(url).await?.text().await
}

// ---- 14.5: sqlx binds-only queries (sqlite bundled, in-memory) ------------

/// CREATE + INSERT with binds + `query_as` SELECT with a bind.
/// In-memory SQLite: pool capped at 1 connection (each extra connection
/// would be a separate empty `:memory:` database).
pub async fn sqlx_round_trip() -> Result<(i64, String), sqlx::Error> {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await?;
    sqlx::query("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO users (id, name) VALUES (?, ?)")
        .bind(7i64)
        .bind("ada")
        .execute(&pool)
        .await?;
    // Parameterized binds only — never format! SQL text (14.5).
    let row: Option<(i64, String)> = sqlx::query_as("SELECT id, name FROM users WHERE id = ?")
        .bind(7i64)
        .fetch_optional(&pool)
        .await?;
    pool.close().await;
    row.ok_or(sqlx::Error::RowNotFound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt as _; // oneshot

    #[tokio::test]
    async fn join_and_select_work() {
        assert_eq!(join_pair().await, (1, 2));
        assert_eq!(select_first().await, "timed out");
    }

    #[tokio::test]
    async fn timeout_spawn_channel_work() {
        assert!(finishes_within(Duration::from_secs(1), async {}).await);
        assert!(
            !finishes_within(
                Duration::from_millis(1),
                tokio::time::sleep(Duration::from_secs(10))
            )
            .await
        );
        assert_eq!(spawn_double(21).await, 42);
        assert_eq!(channel_sum(vec![1, 2, 3, 4]).await, 10);
        assert_eq!(stream_sum(&[5, 6, 7]).await, 18);
    }

    #[tokio::test]
    async fn axum_routes_work_without_a_socket() {
        let health_resp = build_app()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health_resp.status(), StatusCode::OK);

        let user_resp = build_app()
            .oneshot(
                Request::builder()
                    .uri("/users/7")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(user_resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(user_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let user: User = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            user,
            User {
                id: 7,
                name: "user 7".into()
            }
        );

        let missing = build_app()
            .oneshot(
                Request::builder()
                    .uri("/users/nope")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn argon2_round_trip_and_rejects_wrong() {
        let stored = hash_pw("correct horse battery staple");
        assert!(!stored.contains("correct horse"), "no plaintext in storage");
        assert!(verify_pw("correct horse battery staple", &stored));
        assert!(!verify_pw("wrong password", &stored));
        assert!(!verify_pw("anything", "not a phc string"));
    }

    #[tokio::test]
    async fn tcp_echo_round_trip() {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        // Ephemeral port: bind port 0, kernel assigns — no fixed-port clashes.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(run_echo_server(listener));

        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        stream.write_all(b"hello companion\n").await.unwrap();
        let mut reader = BufReader::new(stream).lines();
        let reply = reader.next_line().await.unwrap().unwrap();
        assert_eq!(reply, "echo: hello companion");

        server.abort();
    }

    #[tokio::test]
    async fn reqwest_against_local_axum() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, build_app()).await;
        });
        let text = fetch_text(&format!("http://{addr}/health")).await.unwrap();
        assert_eq!(text, "ok");
        server.abort();
    }

    #[tokio::test]
    async fn sqlx_binds_round_trip() {
        assert_eq!(sqlx_round_trip().await.unwrap(), (7, "ada".to_string()));
    }

    #[test]
    fn mmap_counts_err_triples() {
        let mut path = std::env::temp_dir();
        path.push(format!("async-web-mmap-test-{}.log", std::process::id()));
        std::fs::write(&path, b"ok ERR fine ERR!").unwrap();
        let n = count_err_triples(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(n, 2);
    }
}
