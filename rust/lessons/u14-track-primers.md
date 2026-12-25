# Unit 14 — Track Primers (12 micro-lessons)

> **Before you start:** Units 1–13. Pick ONE track (ROADMAP 16b) and
> read its 3-lesson primer end-to-end *before* writing capstone code.
> Each track: foundations → the one hard lesson → shipping checklist.
> No track is “next year” reading anymore — these are the on-ramps.

---

### 14.1 CLI Track I: Argument Shapes

**Idea:** production CLI anatomy: positional file, `--flags` with
values, subcommands. `clap` derive (7.3) generates parsing + `--help`
+ errors; hand-rolled `env::args` (5.20) was the training-wheels version.

<!-- SNIP:FRAG — needs clap -->
```rust
// Cargo.toml: clap = { version = "4", features = ["derive"] }
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli { #[command(subcommand)] cmd: Cmd }
#[derive(Subcommand)]
enum Cmd {
    Add { title: String },
    List { #[arg(long)] done_only: bool },
    Done { index: usize },
}
fn main() { let _ = Cli::parse(); println!("parsed (run with --help)"); }
```

**Try it:** `--help` output review — every flag documented? Defaults sane?
**Checkpoint:** Exit codes for usage vs IO errors documented in `--help`? *(state them)*

### 14.2 CLI Track II: Exit Codes & Stderr

**Idea:** exit codes are API: 0 ok, 1 runtime/IO failure, 2 usage
error (convention). Errors → stderr; data → stdout. `fn main() ->
ExitCode` or `process::exit` with the mapping written down.

<!-- SNIP:OK -->
```rust
use std::process::ExitCode;
fn run() -> Result<(), String> { Err("demo failure".into()) }
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::from(0),
        Err(e) => { eprintln!("error: {e}"); ExitCode::from(1) }  // usage → 2 in real tools
    }
}
```

**Try it:** shell-test your capstone: `$?` after success/failure/usage (pwsh: `$LASTEXITCODE`).
**Gotcha:** PowerShell prints cargo noise on stderr even on success (1.1) — judge by exit code + output, not colour.
**Checkpoint:** Data on stdout, diagnostics on stderr — why? *(piping `tool > out.txt` must stay clean)*

### 14.3 CLI Track III: Shipping the Binary

**Idea:** `cargo build --release`, `strip = true` + `lto` (5.16),
cross-compile targets (`rustup target add …`), `cargo dist`-style
release assets on GitHub. Version from `CARGO_PKG_VERSION`.

<!-- SNIP:OK -->
```rust
fn version_line() -> String {
    // In a real crate: env!("CARGO_PKG_VERSION") reads Cargo.toml's version.
    format!("wc-lite {}", "0.1.0")
}
fn main() { println!("{}", version_line()); }
```

**Try it:** release-build the 12.2 counter; compare debug/release size + strip effect; record in README.
**Checkpoint:** Binary size question answered with numbers? *(SO thread: debuginfo + no strip by default)*

### 14.4 Web Track I: Axum Shape

**Idea:** axum = Tower services + extractors (`State`, `Path`, `Json`).
One framework only (don’t stack axum+actix). Router → handlers →
extractors → responses; `tracing` spans per request.

<!-- SNIP:FRAG — companion-verified: companions/async-web (axum 0.8.9, tokio 1.55, tower 0.5.3); needs its crate, see companions/ -->
```rust
use axum::{extract::Path, routing::get, Json, Router};
use serde::Serialize;

#[derive(Serialize)]
pub struct User { pub id: i64, pub name: String }

async fn health() -> &'static str { "ok" }

async fn user_by_id(Path(id): Path<i64>) -> Json<User> {
    Json(User { id, name: format!("user {id}") })
}

pub fn build_app() -> Router {
    Router::new()
        .route("/health", get(health))
        // axum 0.8 path syntax is {id}, not :id (0.7 style)
        .route("/users/{id}", get(user_by_id))
}
// Verified with tower `oneshot` (no socket): GET /health -> 200 "ok";
// GET /users/7 -> 200 {"id":7,"name":"user 7"}; GET /users/nope -> 400.
// Serve for real: axum::serve(listener, build_app()).await
```

**Try it:** serve `build_app()` and `curl localhost:PORT/health` + `/users/7` prove the loop for real.
**Gotcha:** `Path<i64>` parse failures are 400s from axum (verified: `/users/nope` -> 400) — your health route proves extraction works.
**Checkpoint:** TraceLayer gives you? *(request/response spans in tracing)*

### 14.5 Web Track II: SQLx Safety

**Idea:** compile-time-checked queries, **parameterized binds only**:
`query("… WHERE id = ?").bind(id)`. String-formatted SQL is injection —
grep-prove zero occurrences. Migrations via sqlx-cli; SQLite for dev,
Postgres for prod shape.

<!-- SNIP:FRAG — companion-verified: companions/async-web (sqlx 0.9.1 sqlite bundled, executed in-memory); needs its crate, see companions/ -->
```rust
// Cargo.toml: sqlx = { version = "0.9", default-features = false,
//                     features = ["runtime-tokio", "sqlite"] }
// (add "tls-rustls" + a postgres feature for a hosted Postgres in prod)
/// CREATE + INSERT with binds + `query_as` SELECT with a bind.
/// In-memory SQLite: pool capped at 1 connection (each extra connection
/// would be a separate empty `:memory:` database).
pub async fn sqlx_round_trip() -> Result<(i64, String), sqlx::Error> {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await?;
    sqlx::query("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
        .execute(&pool).await?;
    sqlx::query("INSERT INTO users (id, name) VALUES (?, ?)")
        .bind(7i64).bind("ada").execute(&pool).await?;
    // Parameterized binds only — NEVER format! SQL text (injection).
    let row: Option<(i64, String)> =
        sqlx::query_as("SELECT id, name FROM users WHERE id = ?")
            .bind(7i64).fetch_optional(&pool).await?;
    pool.close().await; // close the in-memory pool
    row.ok_or(sqlx::Error::RowNotFound)
}
// Verified by test: round-trip returns (7, "ada").
```

**Try it:** `cargo install sqlx-cli`; one migration up/down on a temp SQLite file.
**Checkpoint:** Audit command? *(`grep -rn "format!" src/` zero SQL hits)*

### 14.6 Web Track III: Auth Done Right

**Idea:** passwords hashed with `argon2` (never plaintext, never `sha256`
for passwords); sessions/JWTs signed; errors don’t leak which field
failed. `password-hash` crate for salt+hash storage format.

<!-- SNIP:FRAG — companion-verified: companions/async-web (argon2 0.5.3); needs its crate, see companions/ -->
```rust
// Cargo.toml: argon2 = "0.5", rand_core = { version = "0.6", features = ["getrandom"] }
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
// Verified by test: stored hash contains no plaintext; correct password
// verifies, wrong password and garbage stored strings are rejected.
// NOTE: argon2 0.6 changed this API — pin "0.5" as above (LIBRARIES §11).
```

**Try it:** sign-up → stored `SaltString` hash (inspect DB — no plaintext); wrong password → generic 401.
**Checkpoint:** Why argon2 over sha256 for passwords? *(memory-hard, salted — GPU-resistant by design)*

### 14.7 Systems Track I: mmap & Fast IO

**Idea:** memory-map files (`memmap2`) for zero-copy scanning; hashing
fast paths; benchmark against shell tools honestly (sometimes `rg`/`wc`
win — publish that too).

<!-- SNIP:FRAG — companion-verified: companions/async-web (memmap2 0.9.12); needs its crate, see companions/ -->
```rust
// Cargo.toml: memmap2 = "0.9"
/// Count `ERR` triples (windows of 3 bytes) via a read-only mmap.
pub fn count_err_triples(path: &std::path::Path) -> std::io::Result<usize> {
    let file = std::fs::File::open(path)?;
    // SAFETY: opened read-only and not modified while the map lives;
    // no concurrent writer (invariant from 14.7 Checkpoint / 18.9).
    let map = unsafe { memmap2::Mmap::map(&file)? };
    Ok(map.windows(3).filter(|w| *w == b"ERR").count())
}
// Verified by test: file "ok ERR fine ERR!" -> 2.
```

**Try it:** count lines via mmap vs `BufReader` (12.8) — Criterion table decides.
**Checkpoint:** `Mmap::map` is unsafe because? *(file can change under you — SIGBUS/invalidation is your invariant)*

### 14.8 Systems Track II: Signals & Platform Handles

**Idea:** Unix: `signal-hook` for SIGINT/SIGTERM graceful shutdown.
Windows (this host): `std::os::windows::io` handles; `std::os::fd` is
Unix-only — gate with `#[cfg(unix)]`, never assume.

<!-- SNIP:FRAG — needs signal-hook (Unix) -->
```rust
// #[cfg(unix)]
// fn wait_for_sigint() -> Result<(), signal_hook::io::Error> {
//     signal_hook::iterator::Signals::new([signal_hook::consts::SIGINT])?
//         .forever().next();
//     Ok(())
// }
fn main() { println!("platform handles are cfg-gated — 14.8 map"); }
```

**Try it:** `#[cfg(windows)] use std::os::windows::io::AsHandle;` smoke-check both cfgs compile (`cargo check` host = windows here).
**Gotcha:** the ROADMAP originally said `std::os::fd` — on this Windows host the counterpart is `std::os::windows::io`.
**Checkpoint:** Graceful shutdown = ? *(stop accepting, drain in-flight, flush, exit 0)*

### 14.9 Systems Track III: no_std Awareness

**Idea:** `core` (no alloc) + `alloc` layers under std. `#![no_std]`
crates + `heapless` fixed collections trade convenience for control.
Read-level mastery here; embedded track goes deeper with hardware.

<!-- SNIP:OK -->
```rust
#![no_std] // shape marker for this lesson's snippet crate only
extern crate alloc;
use alloc::vec::Vec as AVec;
fn sum(v: &[i32]) -> i32 { v.iter().sum() }
fn no_std_demo() {
    let v = AVec::from([1, 2, 3]);
    println!("sum={} (compiled WITH std in this harness — no_std is the shape)", sum(&v));
}
```

**Try it:** `cargo check --target thumbv7em-none-eabihf` after `rustup target add …` (needs the target; errors are the lesson).
**Checkpoint:** `core` vs `alloc`? *(core = no heap; alloc = heap collections without std)*

### 14.10 Wasm Track I: wasm-bindgen

**Idea:** `#[wasm_bindgen] pub fn` exports Rust fns to JS; `web-sys`
wraps DOM APIs. Logic stays testable natively (pure fns first).

<!-- SNIP:FRAG — companion-verified: companions/wasm (wasm-bindgen 0.2.131 compiled for wasm32 + executed under Node); needs its crate + target, see companions/ -->
```rust
// Cargo.toml: wasm-bindgen = "0.2" (+ web-sys features as needed for DOM)
// [lib] crate-type = ["cdylib", "rlib"]
use wasm_bindgen::prelude::*;

/// Callable from JavaScript: `greet("killywilly")` -> `"hello, killywilly"`.
#[wasm_bindgen]
pub fn greet(name: &str) -> String { format!("hello, {name}") }

#[wasm_bindgen]
pub fn add(a: i32, b: i32) -> i32 { a + b }
// Verified: `cargo build --target wasm32-unknown-unknown`, glue generated
// with wasm-bindgen-cli --target nodejs, both fns called under Node.
// trunk/browser serving (14.11) is NOT installed here — that path stays a Try-it.
```

**Try it:** native `cargo test` the pure logic *before* any Wasm build; then `trunk build`.
**Gotcha:** `&str` across the boundary copies — pass owned/id-sized data at the seam.
**Checkpoint:** Why keep DOM code thin? *(untestable natively; logic must live in plain fns)*

### 14.11 Wasm Track II: Shipping Static

**Idea:** `trunk build --release` → `dist/` static assets; deploy to
GitHub Pages/any static host. Size budgets (`strip`, `opt-level=z` in a
Wasm profile) reported in README.

```powershell
cargo install trunk wasm-bindgen-cli
trunk build --release
# <meta viewport> + <base href="/"> in index.html for Pages subpath deploys
```

**Try it:** serve `dist/` locally; verify zero console errors; record bundle size.
**Checkpoint:** Deploy artefact? *(dist/ static files — no server code)*

### 14.12 Embedded Track: Cross-Compile Loop

**Idea:** `rustup target add thumbv7em-none-eabihf`; `embedded-hal`
traits; `probe-rs`/`cargo embed` flash+log; `defmt` deferred logging.
Hardware required — the lesson is the loop, done once on a real board.

```powershell
rustup target add thumbv7em-none-eabihf
cargo install probe-rs-tools
cargo embed
```

**Try it:** blink + one `defmt::info!` line in probe output; README carries the photo/log.
**Gotcha:** no `std`, no heap by default — `heapless` collections (LIBRARIES §16); panics halt (handler), they don’t unwind to a shell.
**Checkpoint (Unit 14 gate):** chosen track’s 3 lessons done + primer written + first artefact running (binary serves / page loads / board blinks).

---

**Next:** [Unit 15 — Graduation](u15-graduation.md) ·
Tracks: [`ROADMAP.md` 16b](../ROADMAP.md) · crates: [`LIBRARIES.md`](../LIBRARIES.md)