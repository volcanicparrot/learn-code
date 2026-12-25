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

**Do it now (60 seconds, before scrolling):** `--help` output review — every flag documented? Defaults sane?
**Checkpoint:** Exit codes for usage vs IO errors documented in `--help`? *(state them)*


**Quick check** (try it before peeking):

CLI Track I — MCQ [B] †**
With 14.1's clap derive (`Done { index: usize }`, `List { done_only }`)
using `Cli::parse()`: what happens on `done abc`, and what is the
testable alternative?
A. Returns `Err` from `parse()` (exit 1); use `Cli::try_parse()` and inspect `ErrorKind`
B. Process exits itself with usage code 2 and prints usage to stderr; use `Cli::try_parse()` to capture the error in tests
C. `index` defaults to 0; pass `--index=abc` next time
D. Panics with a Rust backtrace; no alternative exists

<details>
<summary>Answer</summary>

· 14.1 MCQ [B] † — B.**
Clap `parse()` handles errors/help by exiting the process (usage
errors exit 2, usage text to stderr); `try_parse()` returns the
`Result` (`ErrorKind::ValueValidation`, exit_code 2 — probed: `done abc`
→ kind=ValueValidation, process exit 2; `list --done-only` →
parsed `List { done_only: true }`, exit 0) so tests can assert
without killing the harness.
`done abc` never reaches your `match` — exhaustiveness protects
subcommand handling, not argument validation, which clap owns.

</details>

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

**Do it now (60 seconds, before scrolling):** shell-test your capstone: `$?` after success/failure/usage (pwsh: `$LASTEXITCODE`).
**Gotcha:** PowerShell prints cargo noise on stderr even on success (1.1) — judge by exit code + output, not colour.
**Checkpoint:** Data on stdout, diagnostics on stderr — why? *(piping `tool > out.txt` must stay clean)*


**Quick check** (try it before peeking):

Exit Codes & Stderr — Predict [A] ★ †**
You run 14.2's snippet (`run()` errs, main prints `error: …`,
returns `ExitCode::from(1)`) from PowerShell, then immediately print
both `$?` and `$LASTEXITCODE`. Predict both values and which stream
got `error: demo failure`.

<details>
<summary>Answer</summary>

· 14.2 Predict [A] ★ † — `$?=False`, `$LASTEXITCODE=1`, stderr.**
Probed with the lesson's exact main returning `ExitCode::from(1)`:
stderr gets `error: demo failure`; immediate `$?` is `False`
(PowerShell boolean, PS7 semantics), `$LASTEXITCODE` is `1`.
Examiners: any answer quoting `$? = 1` has imported bash semantics
into pwsh — the exact trap. Data/diagnostics rule stands (pipe
test: stdout redirect must not capture the error line).

</details>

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

**Do it now (60 seconds, before scrolling):** release-build the 12.2 counter; compare debug/release size + strip effect; record in README.
**Checkpoint:** Binary size question answered with numbers? *(SO thread: debuginfo + no strip by default)*


**Quick check** (try it before peeking):

Shipping the Binary — Fix [B]**
```text
fn version_line() -> String { format!("wc-lite {}", "0.1.0") }
```
This is 14.3's snippet. You bump `Cargo.toml` to `0.2.0`, rebuild
`--release`, and `--version` still prints 0.1.0. Give the one-line
fix (for use inside a cargo package) and state when the new version
will actually appear in binaries.

<details>
<summary>Answer</summary>

· 14.3 Fix [B] — fix line + timing.**
```text
format!("wc-lite {}", env!("CARGO_PKG_VERSION"))
```
Inside a cargo package this expands at compile time from
`Cargo.toml`; the new version appears only after a rebuild with
the bumped manifest (stale binaries keep the old string — probed
shape: scratch `env!("CARGO_PKG_VERSION")` under cargo prints the
manifest version). The `SNIP:OK` hardcode passes the snippet
harness precisely because it avoids the cargo env — name that
trade-off to pass.

</details>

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

**Do it now (60 seconds, before scrolling):** serve `build_app()` and `curl localhost:PORT/health` + `/users/7` prove the loop for real.
**Gotcha:** `Path<i64>` parse failures are 400s from axum (verified: `/users/nope` -> 400) — your health route proves extraction works.
**Checkpoint:** TraceLayer gives you? *(request/response spans in tracing)*


**Quick check** (try it before peeking):

Web Track I — Write-3 [A] ★**
In exactly 3 sentences, explain to an Express developer: what
happens on `GET /users/nope` against 14.4's `Path<i64>` handler
(status, does the handler run, what body), and the one sentence
that warns them `req.params`-style "handler always runs" thinking
is wrong here.

<details>
<summary>Answer</summary>

· 14.4 Write-3 [A] ★ — model (3 sentences).**
"(1) `GET /users/nope` returns 400 Bad Request with body
`Invalid URL: Cannot parse nope to a i64` (probed) and the handler
never runs — axum's `Path<i64>` extractor rejects before dispatch.
(2) Unlike Express, where `req.params.id` is always a string and
your handler always executes (validation is your job), a typed
extractor makes parse failure a framework rejection. (3) Your
handler code only ever sees values that already parsed — domain
rules (e.g. negative ids, probed 200 for `/users/-3`) are still
yours to enforce."

</details>

### 14.5 Web Track II: SQLx Safety

**Idea:** runtime queries with **parameterized binds only**:
`query("… WHERE id = ?").bind(id)`. (Compile-time checking against a
schema is the *macro* API — `query!`/`query_as!`, needs `DATABASE_URL`
or a `.sqlx` cache at build time; the function forms below are runtime
strings, checked by the tests, not the compiler.) String-formatted SQL
is injection — grep-prove zero occurrences. SQLite uses `?` placeholders;
Postgres uses `$1`, `$2`, … Migrations via sqlx-cli; SQLite for dev,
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

**Do it now (60 seconds, before scrolling):** `cargo install sqlx-cli`; one migration up/down on a temp SQLite file.
**Checkpoint:** Audit command? *(`grep -rn "format!" src/` zero SQL hits)*


**Quick check** (try it before peeking):

Web Track II — MCQ [B] ★**
Which sqlx call is compile-time-checked against the database schema?
A. `sqlx::query("SELECT … WHERE id = ?").bind(id)`
B. `sqlx::query_as("SELECT … WHERE id = ?").bind(id)`
C. `sqlx::query!(…)` (macro, needs DATABASE_URL or .sqlx cache at build)
D. All three — sqlx checks every query string at compile time

<details>
<summary>Answer</summary>

· 14.5 MCQ [B] ★ — C.**
Only `query!`/`query_as!` macros check SQL against a live schema
(or `.sqlx` offline cache) at compile time. `query()`/`query_as()`
(A/B) are runtime-checked strings — the lesson's headline applied
to its own snippet is the trap (see §1, 14.5). Bonus discriminator
for oral follow-up: Postgres placeholders are `$1…`, not `?`.

</details>

### 14.6 Web Track III: Auth Done Right

**Idea:** passwords hashed with `argon2` (never plaintext, never `sha256`
for passwords); errors don’t leak which field failed. `password-hash`
crate for salt+hash storage format. (Sessions/JWTs are a following step —
not covered by the snippet below.) Async note: hashing is *slow by
design* (hundreds of ms) — in an axum handler run it via
`tokio::task::spawn_blocking` so a login can't stall a worker thread;
the `expect` in `hash_pw` is acceptable only because params are constants
— in a library API return the error instead.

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

**Do it now (60 seconds, before scrolling):** sign-up → stored `SaltString` hash (inspect DB — no plaintext); wrong password → generic 401.
**Checkpoint:** Why argon2 over sha256 for passwords? *(memory-hard, salted — GPU-resistant by design)*


**Quick check** (try it before peeking):

Web Track III — Predict [A] ★ †**
With 14.6's `hash_pw`/`verify_pw` and stored hash `h = hash_pw("hunter2")`,
predict the tuple `(verify_pw("hunter2",&h), verify_pw("WRONG",&h),
verify_pw("hunter2","notaphc"))` and whether calling `hash_pw`
directly inside an async axum handler is safe (one clause).

<details>
<summary>Answer</summary>

· 14.6 Predict [A] ★ † — (true, false, false); not safe direct.**
`verify_pw` correct→`true`, wrong→`false`, garbage PHC→`false`
(companion assertions; outside-probe tuple recorded in Appendix
A). Stored hash contains no plaintext substring (PHC string with
salt). Direct call in an async handler: **unsafe-by-blocking** —
argon2 at default params is synchronous CPU/memory-hard work
(probe-timed; tens-to-hundreds of ms class) occupying a tokio
worker thread — probed one `hash_pw` at 715 ms on this host in
the debug build (params `m=19456,t=2,p=1` visible in the PHC
string; release will be faster but remains a blocking-class
cost per login); production shape is
`tokio::task::spawn_blocking(move || hash_pw(&pw)).await` (and
`verify_pw` likewise), plus returning typed errors instead of
`hash_pw`'s internal `.expect` panic.

</details>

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

**Do it now (60 seconds, before scrolling):** count lines via mmap vs `BufReader` (12.8) — Criterion table decides.
**Checkpoint:** `Mmap::map` is unsafe because? *(file can change under you — SIGBUS/invalidation is your invariant)*



**Quick check** (try it before peeking):

map [MCQ · B] ★**
With `memmap2 = "=0.9.12"` (the companion pin), calling the lesson's
unguarded `count_err_triples` on an **empty file**:
A. `Ok(0)` on Windows, `Err(InvalidInput)` on Linux — add the len guard
B. `Ok(0)` on both; 0.9.12 maps a 1-byte backing internally and exposes a
   0-length slice on Unix (and a marker-pointer empty map on Windows)
C. Panics on both platforms
D. `Ok(0)` on Linux, `Err` on Windows

<details>
<summary>Answer</summary>

— B.** Windows empty → `Ok(0)` **[probe mmap-probe]**; Linux
`unix.rs` in 0.9.12 does `map_len.max(1)` with the POSIX zero-length
comment and keeps the public slice at length 0, and Windows does the
marker-pointer equivalent **[doc — source-verified]**. The len guard is
harmless but unnecessary on the pin; the real hazard is concurrent
truncation → SIGBUS **[doc]**. Overlap: `"ERRERR"` → 2, `"EERRR"` → 1
**[probe mmap-probe]** (sliding `windows(3)`, unlike `grep -c`).

</details>
### 14.8 Systems Track II: Signals & Platform Handles

**Idea:** async shutdown works cross-platform today: `tokio::signal::ctrl_c().await`
races your accept loop on Windows *and* Unix (use that first). Unix-only
raw signals: `signal-hook` for SIGINT **and SIGTERM** (systemd stops with
TERM; INT alone never arrives from `systemctl stop` — then `TimeoutStopSec`
escalates to SIGKILL). Platform handles: Windows
(this host) `std::os::windows::io`; `std::os::fd` is Unix-only — gate
with `#[cfg(unix)]`, never assume.

<!-- SNIP:FRAG — needs signal-hook (Unix) -->
```rust
// #[cfg(unix)]
// fn wait_for_signal() -> Result<(), std::io::Error> {
//     // (signal_hook::io::Error does not exist — E0433; it's std::io::Error)
//     let mut signals = signal_hook::iterator::Signals::new([
//         signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM])?;
//     signals.forever().next();
//     Ok(())
// }
fn main() { println!("platform handles are cfg-gated — 14.8 map"); }
```

**Do it now (60 seconds, before scrolling):** `#[cfg(windows)] use std::os::windows::io::AsHandle;` — check the windows branch with `cargo check`, the `#[cfg(unix)]` branch with `cargo check --target x86_64-unknown-linux-gnu` (host `cargo check` on Windows cannot see the unix branch).
**Gotcha:** the ROADMAP originally said `std::os::fd` — on this Windows host the counterpart is `std::os::windows::io`.
**Checkpoint:** Graceful shutdown = ? *(stop accepting, drain in-flight, flush, exit 0)*



**Quick check** (try it before peeking):

ignals [Predict · A]**
You paste §14.8's snippet verbatim (only adding `signal-hook = "0.4"` as
a unix dep) into a fresh lib crate and run
`cargo check --target x86_64-unknown-linux-gnu`. Predict: does it
compile? If not, name the first error (code + message essence). Then
predict what a systemd stop (`SIGTERM`) does to a service built from the
*fixed-int-only* version.

<details>
<summary>Answer</summary>

—** Verbatim: **fails to compile**, first error **`E0433`: cannot
find `io` in `signal_hook`** (`signal_hook::io::Error` does not exist in
0.4.6) **[probe sigverbatim]**. With that one path fixed to
`std::io::Error` it compiles (temporary + `forever().next()` is sound)
**[probe sigverbatim2]**; `tokio::signal::unix::signal(SignalKind::terminate())`
is the tokio-native TERM spelling and both unix branches compile under
`cargo check --target x86_64-unknown-linux-gnu` **[probe tokio-probe]**,
while host `cargo check` cannot see the unix branch at all. A fixed
**INT-only** service ignores systemd's `SIGTERM` (15): systemd escalates
to `SIGKILL` after `TimeoutStopSec` with no drain **[doc]** — `ctrl_c()`
covers console INT/SIGINT only, never TERM on either platform **[doc]**.

---

</details>
### 14.9 Systems Track III: no_std Awareness

**Idea:** `core` (no alloc) + `alloc` layers under std. `#![no_std]`
crates + `heapless` fixed collections trade convenience for control.
Read-level mastery here; embedded track goes deeper with hardware.

<!-- SNIP:FRAG — shape only (a real no_std binary needs #![no_main] + a panic handler + allocator; verified: this shape fails standalone) -->
```rust
#![no_std]
extern crate alloc;
use alloc::vec::Vec as AVec;
fn sum(v: &[i32]) -> i32 { v.iter().sum() }
fn no_std_demo() -> i32 {
    let v = AVec::from([1, 2, 3]);
    sum(&v) // 6 — no println! available without std
}
```

**Do it now (60 seconds, before scrolling):** `cargo check --target thumbv7em-none-eabihf` after `rustup target add …` (needs the target; errors are the lesson).
**Checkpoint:** `core` vs `alloc`? *(core = no heap; alloc = heap collections without std)*


**Quick check** (try it before peeking):

Systems Track III — MCQ [A]**
You paste 14.9's snippet verbatim into a new bin crate
(`#![no_std]`, `extern crate alloc;`, `println!` in `no_std_demo`,
`fn main`). What happens first?
A. Compiles and prints `sum=6 …` — marker attributes are ignored
B. `cannot find macro println in this scope` (then allocator/panic-handler/lang-item failures behind it)
C. Only a warning — `extern crate alloc;` re-enables std macros
D. Runtime panic on first `println!`

<details>
<summary>Answer</summary>

· 14.9 MCQ [A] — B.**
Probed verbatim (standalone bin and repo-verifier lib mode):
first failure `cannot find macro println in this scope`; behind
it, no-global-allocator, missing `#[panic_handler]`, unwinding
unsupported, and `fn main` needs std's lang item (real embedded
bins use `#![no_main]` + panic handler + allocator). `extern
crate alloc;` gives `alloc::vec::Vec`, not std macros (C wrong).
The lesson's own comment concedes the harness compiles it "WITH
std" — the `SNIP:OK` marker is therefore false (§1, 14.9).

</details>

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

**Do it now (60 seconds, before scrolling):** native `cargo test` the pure logic *before* any Wasm build; then `trunk build`.
**Gotcha:** `&str` across the boundary copies — pass owned/id-sized data at the seam.
**Checkpoint:** Why keep DOM code thin? *(untestable natively; logic must live in plain fns)*


**Quick check** (try it before peeking):

Wasm Track I — Predict [B] †**
From Node against the companion wasm build: predict outcomes of
`greet("ada")`, `add(2,3)`, `greet(7)`, `add(2147483647, 1)` (values
or throws — name the error type where it throws).

<details>
<summary>Answer</summary>

· 14.10 Predict [B] † — values, 5, trap, trap.**
Node-executed against companion pkg: `greet("ada")→"hello, ada"`,
`add(2,3)→5`, `greet(7)` throws `RuntimeError: unreachable`
(wasm trap — JS callers get no friendly TypeError and no partial
value), `add(2147483647,1)` traps `unreachable` in the debug
build (overflow panic lowers to unreachable in wasm; release
wraps). Passing numbers/ids rather than strings across the seam
avoids both the copy cost and this whole failure class.

</details>

### 14.11 Wasm Track II: Shipping Static

**Do it now (60 seconds, before scrolling):** serve `dist/` locally; verify zero console errors; record bundle size.
**Idea:** `trunk build --release` → `dist/` static assets; deploy to
GitHub Pages/any static host. Size budgets (`strip`, `opt-level=z` in a
Wasm profile) reported in README.

```powershell
cargo install trunk wasm-bindgen-cli
trunk build --release
# <meta viewport> in index.html; for Pages PROJECT sites (subpath /repo/)
# use <base href="./"> or trunk --public-url /repo/ — href="/" breaks subpaths.
# wasm-bindgen-cli version must match the crate's wasm-bindgen version.
```


**Checkpoint:** Deploy artefact? *(dist/ static files — no server code)*


**Quick check** (try it before peeking):

Wasm Track II — Fix [B] ★**
Your trunk site deploys to a GitHub Pages *project* site
(`https://you.github.io/rust-demo/`). Following 14.11 literally you
added `<base href="/">`. Assets 404. Give the corrected line(s)
(any correct option) and the one-sentence reason.

<details>
<summary>Answer</summary>

· 14.11 Fix [B] ★ — model fix.**
Project Pages: use `<base href="./">` (or `trunk build
--public-url ./` / `/rust-demo/`). Reason: Pages project sites
serve under the `/rust-demo/` subpath, so root-absolute `/`
resolves assets outside the repo path → 404. `/` is correct only
for a user/root site. (Vite `base: './'` analogue — the JS
instinct the lesson overrides.)

</details>

### 14.12 Embedded Track: Cross-Compile Loop

**Do it now (60 seconds, before scrolling):** blink + one `defmt::info!` line in probe output; README carries the photo/log.
**Idea:** `rustup target add thumbv7em-none-eabihf`; `embedded-hal`
traits; `probe-rs`/`cargo embed` flash+log; `defmt` deferred logging.
Hardware required — the lesson is the loop, done once on a real board.

```powershell
rustup target add thumbv7em-none-eabihf
cargo install probe-rs-tools
cargo embed
```


**Gotcha:** no `std`, no heap by default — `heapless` collections (LIBRARIES §16); panics halt (handler), they don’t unwind to a shell.
**Checkpoint (Unit 14 gate):** chosen track’s 3 lessons done + primer written + first artefact running (binary serves / page loads / board blinks).

**Quick check** (try it before peeking):

Embedded Track — Write-3 [A]**
In exactly 3 lines, order a board bring-up loop for a learner whose
board is Cortex-M0: target triple you must match to the board,
first verification that needs no hardware, first artefact that
proves the loop end-to-end.

<details>
<summary>Answer</summary>

· 14.12 Write-3 [A] — model (3 lines).**
Target: Cortex-M0 ⇒ `thumbv6m-none-eabihf` (not 14.12's
M4F/M7 `thumbv7em-none-eabihf` — match the board or `cargo check`
lies). No-hardware first proof: `cargo check --target
thumbv6m-none-eabihf` green (catches std/alloc leakage).
End-to-end proof: flash via probe-rs (`cargo embed`/probe-rs run)
and capture one `defmt::info!` line (with `defmt-rtt` logger
installed) in targed output/README log.

</details>


---

**Next:** [Unit 15 — Graduation](u15-graduation.md) ·
Tracks: [`ROADMAP.md` 16b](../ROADMAP.md) · crates: [`LIBRARIES.md`](../LIBRARIES.md)