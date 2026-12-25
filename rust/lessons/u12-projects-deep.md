# Unit 12 — Project Studio (16 micro-lessons)

> **Before you start:** Units 1–11 done. This unit is *building*, not
> reading: one small project per lesson, each extending the previous
> tool. Every starter compiles (FRAG only where a crate is named);
> the TODO is your job. Projects ladder: [`PROJECTS.md`](../PROJECTS.md) #1–50.
> Reference: [`SYNTAX.md`](../SYNTAX.md) · crates: [`LIBRARIES.md`](../LIBRARIES.md)

---

### 12.1 Project: Temperature Converter v2

**Idea:** rebuild Unit 1's converter as a *tested library fn* — parse, convert, format — with `Result` errors, not panics.

<!-- SNIP:OK -->
```rust
#[derive(Debug, PartialEq)]
enum TempErr { Empty, BadNumber(String), BadUnit(String) }
impl std::fmt::Display for TempErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TempErr::Empty => write!(f, "empty input"),
            TempErr::BadNumber(s) => write!(f, "not a number: {s}"),
            TempErr::BadUnit(u) => write!(f, "unknown unit (use c/f): {u}"),
        }
    }
}
impl std::error::Error for TempErr {}
fn convert(input: &str) -> Result<String, TempErr> {
    let mut parts = input.split_whitespace();
    let num_s = parts.next().ok_or(TempErr::Empty)?;
    let unit = parts.next().ok_or_else(|| TempErr::BadUnit("missing".into()))?;
    let n: f64 = num_s.parse().map_err(|_| TempErr::BadNumber(num_s.to_string()))?;
    let out = match unit.to_ascii_lowercase().as_str() {
        "c" => format!("{:.1}F", n * 9.0 / 5.0 + 32.0),
        "f" => format!("{:.1}C", (n - 32.0) * 5.0 / 9.0),
        other => return Err(TempErr::BadUnit(other.to_string())),
    };
    Ok(out)
}
fn main() {
    for s in ["100 c", "32 f", "abc x", ""] {
        println!("{s:?} -> {:?}", convert(s));
    }
}
#[test]
fn converts() {
    assert_eq!(convert("100 c").unwrap(), "212.0F");
    assert!(convert("").is_err());
}
```

**Build:** stdin loop (EOF-safe, 1.14) calling `convert`; ≥4 tests incl. both directions + both error kinds.
**Checkpoint:** no `unwrap` outside tests/`main`; errors name the bad token.

### 12.2 Project: File Word Counter

**Idea:** Unit 5.20's skeleton, finished properly: `wc-lite` counting words/chars/lines with match-first IO (2.20).

<!-- SNIP:OK -->
```rust
use std::io;
#[derive(Debug)]
enum WcErr { Usage(String), Io(io::Error) }
impl std::fmt::Display for WcErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WcErr::Usage(m) => write!(f, "usage: wc-lite <file>\n{m}"),
            WcErr::Io(e) => write!(f, "io error: {e}"),
        }
    }
}
impl std::error::Error for WcErr {}
impl From<io::Error> for WcErr { fn from(e: io::Error) -> Self { WcErr::Io(e) } }
fn run() -> Result<(), WcErr> {
    let mut args = std::env::args();
    let _prog = args.next();
    let path = args.next().ok_or_else(|| WcErr::Usage("missing file argument".into()))?;
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(WcErr::Usage(format!("no such file: {path}")));
        }
        Err(e) => return Err(WcErr::Io(e)),
    };
    println!("{} {} {}", text.split_whitespace().count(), text.chars().count(), text.lines().count());
    Ok(())
}
fn main() {
    if let Err(e) = run() { eprintln!("error: {e}"); std::process::exit(1); }
}
#[test]
fn missing_is_usage_not_panic() {
    // (unit-test the mapper, not main: NotFound → WcErr::Usage shape is visible above)
    assert!(format!("{}", WcErr::Usage("x".into())).contains("usage"));
}
```

**Build:** compare against `wc`/`wc -w` on three fixtures (empty, unicode, CRLF); README table.
**Checkpoint:** missing file = usage error exit 1, never a backtrace.

### 12.3 Project: CSV Summariser

**Idea:** parse `name,value` rows (no `csv` crate yet — hand-split first), group by name with the Entry API, print sorted totals.

<!-- SNIP:OK -->
```rust
use std::collections::HashMap;
fn summarize(csv: &str) -> HashMap<String, i64> {
    let mut totals: HashMap<String, i64> = HashMap::new();
    for line in csv.lines().skip(1) {
        let Some((name, val)) = line.split_once(',') else { continue };
        let Ok(n) = val.trim().parse::<i64>() else { continue };
        *totals.entry(name.trim().to_string()).or_insert(0) += n;
    }
    totals
}
fn main() {
    let csv = "name,value\nada,10\nada,5\nbjarne,7\nbogus-row\nx,zz";
    let mut rows: Vec<_> = summarize(csv).into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    for (n, t) in rows { println!("{n}: {t}"); }
}
#[test]
fn sums() {
    let m = summarize("n,v\na,1\na,2\nb,5");
    assert_eq!(m["a"], 3);
}
```

**Build:** then redo with the `csv` crate (`cargo add csv`, FRAG wiring in LIBRARIES §1) — same output, less hand code. README compares.
**Checkpoint:** malformed rows skipped *and counted* in a `skipped: N` line.

### 12.4 Project: Log Analyser Pipeline

**Idea:** stream a log file with `BufReader::lines`, filter ERROR lines, group by module (`HashMap::entry`), print top-5 — one pipeline (no index loops).

<!-- SNIP:OK -->
```rust
use std::collections::HashMap;
use std::io::{BufRead, BufReader};

fn top_errors(lines: impl Iterator<Item = String>) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for line in lines {
        if let Some(rest) = line.strip_prefix("ERROR ") {
            let module = rest.split(':').next().unwrap_or("?").to_string();
            *counts.entry(module).or_insert(0) += 1;
        }
    }
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.truncate(5);
    v
}
fn main() -> std::io::Result<()> {
    let sample = "INFO boot\nERROR net: timeout\nERROR db: locked\nERROR net: reset";
    let reader = BufReader::new(std::io::Cursor::new(sample));
    for (m, n) in top_errors(reader.lines().map(|l| l.unwrap_or_default())) {
        println!("{m}: {n}");
    }
    Ok(())
}
```

**Build:** point it at a real 10k-line log (generate one); benchmark vs the manual-index version (7.9 Criterion table in README).
**Checkpoint:** one pipeline, zero `for i in 0..len` loops, streaming (no whole-file `read_to_string`).

### 12.5 Project: Expense Tracker

**Idea:** persistent categories via `HashMap` + a tiny text format you define (one `cat|amount|note` per line) — the std-only version before serde (7.1 upgrades it later).

<!-- SNIP:OK -->
```rust
use std::collections::HashMap;
fn totals(text: &str) -> HashMap<String, i64> {
    let mut m: HashMap<String, i64> = HashMap::new();
    for line in text.lines() {
        let mut it = line.splitn(3, '|');
        let (Some(cat), Some(amt)) = (it.next(), it.next()) else { continue };
        let Ok(cents) = amt.trim().parse::<i64>() else { continue };
        *m.entry(cat.trim().to_string()).or_insert(0) += cents;
    }
    m
}
fn main() {
    let data = "food|1299|groceries\nrent|120000|june\nfood|450|coffee\njunk-line";
    for (cat, cents) in totals(data) { println!("{cat}: ${:.2}", cents as f64 / 100.0); }
}
#[test]
fn sums_cents() { assert_eq!(totals("a|100|x\na|50|y")["a"], 150); }
```

**Build:** add/load commands (`add <cat> <cents> <note>`, `list`), file persistence, ≥3 tests. Exit codes: usage errors → 2, IO → 1 (document them).
**Checkpoint:** money in integer cents end-to-end — no float sums anywhere.

### 12.6 Project: Bank Account (Invariants)

**Idea:** struct + methods where invariants are *types*: balance never negative, withdraw returns typed errors, transfer is atomic-or-nothing.

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
enum BankErr { Insufficient { have: i64, want: i64 }, BadAmount(i64) }
impl std::fmt::Display for BankErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BankErr::Insufficient { have, want } => write!(f, "insufficient: have {have}, want {want}"),
            BankErr::BadAmount(a) => write!(f, "amount must be positive: {a}"),
        }
    }
}
impl std::error::Error for BankErr {}
#[derive(Debug)]
struct Account { owner: String, cents: i64 }
impl Account {
    fn new(owner: &str) -> Self { Self { owner: owner.into(), cents: 0 } }
    fn deposit(&mut self, amt: i64) -> Result<(), BankErr> {
        if amt <= 0 { return Err(BankErr::BadAmount(amt)); }
        self.cents += amt; Ok(())
    }
    fn withdraw(&mut self, amt: i64) -> Result<(), BankErr> {
        if amt <= 0 { return Err(BankErr::BadAmount(amt)); }
        if amt > self.cents { return Err(BankErr::Insufficient { have: self.cents, want: amt }); }
        self.cents -= amt; Ok(())
    }
    fn transfer(&mut self, to: &mut Account, amt: i64) -> Result<(), BankErr> {
        self.withdraw(amt)?;          // if this fails, `to` untouched
        to.cents += amt;
        Ok(())
    }
}
fn main() {
    let mut a = Account::new("ada");
    let mut b = Account::new("alan");
    a.deposit(1000).unwrap();
    println!("{:?}", a.transfer(&mut b, 250));
    println!("a={} b={}", a.cents, b.cents);
}
```

**Try it:** failed transfer leaves *both* balances unchanged — test it.
**Checkpoint:** invariant list in README + a test per invariant.

### 12.7 Project: To-Do Workspace

**Idea:** the capstone of Units 2–6: `todo-core` lib (model/storage) + thin `todo-cli` bin, workspace, private fields, typed errors, tests at both levels.

<!-- SNIP:FRAG — workspace layout (two crates on disk) -->
```text
workspace/
├─ Cargo.toml            ([workspace] members = ["crates/*"])
├─ crates/core/
│  ├─ Cargo.toml         (name = "todo-core", edition = "2024")
│  └─ src/lib.rs         (pub fn add(state, title), pub fn list(state) ...)
└─ crates/cli/
   ├─ Cargo.toml         (todo-cli; depends on todo-core by path)
   └─ src/main.rs        (args → core calls → print; exit codes)
```
```rust
// lib.rs shape (compiles as the core's public surface):
pub fn add_line(list: &mut Vec<String>, title: &str) -> Result<(), String> {
    if title.trim().is_empty() { return Err("empty title".into()); }
    list.push(format!("open|{}", title.trim()));
    Ok(())
}
pub fn complete_line(list: &mut Vec<String>, idx: usize) -> bool {
    match list.get_mut(idx) {
        Some(line) if line.starts_with("open|") => { *line = line.replacen("open|", "done|", 1); true }
        _ => false,
    }
}
fn main() {
    let mut list: Vec<String> = Vec::new();
    add_line(&mut list, "ship it").unwrap();
    complete_line(&mut list, 0);
    println!("{:?}", list);
}
```

**Build:** storage = one line per task (`open|title` / `done|title`) via `load_or_empty` (2.20); CLI: `add/list/done <n>`; integration test in `crates/cli/tests/`.
**Checkpoint:** `cargo run -p todo-cli -- add "x"` works; core has zero `println!`.

### 12.8 Project: Parallel Word Counter

**Idea:** Unit 5's tools at real scale: scoped threads over file chunks + `mpsc` results, then the rayon one-liner version with a benchmark table (7.6).

<!-- SNIP:OK -->
```rust
use std::sync::mpsc;
fn count_words_chunk(text: &str) -> usize { text.split_whitespace().count() }
fn main() {
    let text = "the quick brown fox jumps over the lazy dog".repeat(100);
    let owned_chunks: Vec<String> = text.split_inclusive(' ').collect::<Vec<_>>().chunks(100).map(|c| c.concat()).collect();
    let chunks: Vec<&str> = owned_chunks.iter().map(|s| s.as_str()).collect();
    let (tx, rx) = mpsc::channel::<usize>();
    std::thread::scope(|s| {
        for chunk in &chunks {
            let tx = tx.clone();
            s.spawn(move || { let _ = tx.send(count_words_chunk(chunk)); });
        }
    });
    drop(tx);
    let total: usize = rx.iter().sum();
    println!("words={total}");
}
```

**Try it:** rayon version (`par_iter().map(count).sum()`) behind a feature flag; Criterion table serial/scoped/rayon in README.
**Gotcha:** threads for CPU work < file count just add overhead — measure the crossover.
**Checkpoint:** scoped version borrows the text (no `Arc` needed) — say why.

### 12.9 Project: Async HTTP Client

**Idea:** 5.9's pinned wiring, completed: N URLs concurrently, per-request timeout, failures listed not fatal.

<!-- SNIP:FRAG — companion-verified parts: companions/async-web (reqwest 0.12 fetch against local axum + timeout pattern); full multi-URL client below is the project shape, see companions/ -->
```rust
// Cargo.toml: tokio = { version = "1", features = ["full"] }
//             reqwest = { version = "0.12", default-features = false, features = ["rustls-tls"] }
#[tokio::main]
async fn main() {
    let urls = ["https://example.com", "https://invalid.example"];
    let client = reqwest::Client::new();
    for url in urls {
        match tokio::time::timeout(std::time::Duration::from_secs(5), client.get(url).send()).await {
            Ok(Ok(resp)) => println!("{url} -> {}", resp.status()),
            Ok(Err(e)) => eprintln!("{url} failed: {e}"),
            Err(_) => eprintln!("{url} timed out"),
        }
    }
}
```

**Build:** bounded concurrency (`Semaphore`, 8.8) + `join_all` (`futures`); print a summary table. C-compiler prerequisite from 5.9 applies.
**Checkpoint:** one bad URL never kills the run; timeout per request, not global.

### 12.10 Project: TCP Echo Server

**Idea:** tiny async TCP server: accept loop + per-connection spawned tasks, echo lines back, graceful shutdown on Ctrl+C (signal concept).

<!-- SNIP:FRAG — companion-verified: companions/async-web (tokio 1.55); needs its crate, see companions/ -->
```rust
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
                if wr.write_all(format!("echo: {line}\n").as_bytes()).await.is_err() {
                    break;
                }
            }
        });
    }
}
// Verified by test on an ephemeral port (bind 127.0.0.1:0): client sends
// "hello companion\n", receives exactly "echo: hello companion".
// `main` shape: bind 127.0.0.1:4000, then `run_echo_server(listener).await`.
```

**Build:** test with two clients (`nc`/PowerShell `TcpClient`); add a max-connections semaphore (8.8).
**Checkpoint:** serves 2 clients concurrently; disconnect of one doesn’t kill the accept loop.

### 12.11 Project: Shape Engine (Final Form)

**Idea:** Unit 4.24 grown up: parse text → `Box<dyn Area>` collection → sorted table, with generic + dyn engines side by side and typed parse errors (2.21).

<!-- SNIP:OK -->
```rust
trait Area { fn area(&self) -> f64; }
struct Sq(f64);
struct Circle(f64);
impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
impl Area for Circle { fn area(&self) -> f64 { std::f64::consts::PI * self.0 * self.0 } }

#[derive(Debug)]
enum ParseErr { Unknown(String), BadNumber(String) }
impl std::fmt::Display for ParseErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseErr::Unknown(s) => write!(f, "unknown shape: {s}"),
            ParseErr::BadNumber(s) => write!(f, "bad number: {s}"),
        }
    }
}
impl std::error::Error for ParseErr {}
fn parse(spec: &str) -> Result<Box<dyn Area>, ParseErr> {
    let mut it = spec.split_whitespace();
    let kind = it.next().ok_or_else(|| ParseErr::Unknown("empty".into()))?;
    let num = it.next().ok_or_else(|| ParseErr::BadNumber("missing".into()))?;
    let v: f64 = num.parse().map_err(|_| ParseErr::BadNumber(num.to_string()))?;
    Ok(match kind {
        "square" => Box::new(Sq(v)),
        "circle" => Box::new(Circle(v)),
        other => return Err(ParseErr::Unknown(other.to_string())),
    })
}
fn main() -> Result<(), ParseErr> {
    let mut shapes: Vec<Box<dyn Area>> = Vec::new();
    for s in ["square 2", "circle 1", "square 3"] { shapes.push(parse(s)?); }
    shapes.sort_by(|a, b| a.area().total_cmp(&b.area()));
    for s in &shapes { println!("{:.2}", s.area()); }
    Ok(())
}
```

**Try it:** add `Rect` (two numbers) — parse signature change is the lesson.
**Checkpoint:** parse errors are typed; unknown shape never panics.

### 12.12 Project: Published Micro-Crate

**Idea:** the smallest useful crate, published properly (8.12 checklist): e.g. `human-bytes` — `fn fmt_bytes(n: u64) -> String` (“1.2 KiB”).

<!-- SNIP:OK -->
```rust
/// Formats a byte count as human-readable text (`"1.2 KiB"`).
pub fn fmt_bytes(n: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 { value /= 1024.0; unit += 1; }
    if unit == 0 { format!("{n} B") } else { format!("{value:.1} {}", UNITS[unit]) }
}
fn main() {
    for n in [0u64, 999, 1024, 1_500_000] { println!("{n} -> {}", fmt_bytes(n)); }
}
#[test]
fn formats() {
    assert_eq!(fmt_bytes(0), "0 B");
    assert_eq!(fmt_bytes(1024), "1.0 KiB");
}
```

**Build:** `cargo new --lib`, `#![warn(missing_docs)]`, README+CHANGELOG, `cargo publish --dry-run` green in CI, then publish. MSRV pinned.
**Checkpoint:** docs.rs page builds; README has a doctest that passes.

### 12.13 Project: FFI Wrapper

**Idea:** Unit 8.2 completed: safe wrapper over one C function with an invariant table, `build.rs`+`cc`, tests incl. error paths.

<!-- SNIP:FRAG — needs a C toolchain + build.rs/cc -->
```rust
// build.rs: cc::Build::new().file("src/c/abs.c").compile("abs");
// src/c/abs.c: int abs_int(int x) { return x < 0 ? -x : x; }
// lib.rs wrapper:
unsafe extern "C" { fn abs_int(x: i32) -> i32; }
pub fn checked_abs(x: i32) -> i32 {
    // SAFETY: abs_int is pure; i32 trivially valid across FFI for the call.
    unsafe { abs_int(x) }
}
fn main() { println!("{}", checked_abs(-7)); }
```

**Build:** invariant table in README (per `unsafe` block: what/why/how); `cargo +nightly miri test` on the Rust-side parts (8.4).
**Checkpoint:** every `unsafe` block names its guarantee; no raw calls leak into `main`.

### 12.14 Project: Web API (One Framework + One DB)

**Idea:** the narrowed ROADMAP track: *one* framework (`axum` **or** `actix-web`), *one* DB (`sqlx` **or** `diesel`), parameterized queries only, hashed passwords (argon2), migrations, tracing. Shape only — you wire the real thing.

<!-- SNIP:FRAG — companion-verified parts: companions/async-web (axum app + sqlx sqlite binds executed separately); full wired API below is the project shape, see companions/ -->
```rust
// Cargo.toml: axum = "0.8", tokio = { version = "1", features = ["full"] }
//             sqlx = { version = "0.8", features = ["runtime-tokio", "tls-rustls", "sqlite"] }
// Router sketch (parameterized queries ONLY):
//   .route("/users/:id", get(|Path(id): Path<i64>, State(pool): State<Pool>| async move {
//       sqlx::query("SELECT id, name FROM users WHERE id = ?").bind(id).fetch_optional(&pool).await
//   }))
fn main() { println!("wire axum+sqlx per LIBRARIES §5/§7 — see README steps"); }
```

**Build:** CRUD + auth (argon2 hashes, no plaintext passwords), migrations via sqlx-cli, `tracing` spans on handlers, integration tests with a temp DB. Prerequisite primer (SQL/schema) written first.
**Checkpoint:** grep your code: zero string-formatted SQL; zero stored passwords in plaintext.

### 12.15 Project: Wasm Browser Demo

**Idea:** `wasm-bindgen` + `trunk`: pure Rust logic compiled to Wasm, driven from JS/HTML. Prerequisite primer: basic HTML/JS.

<!-- SNIP:FRAG — companion-verified parts: companions/wasm (wasm32 build + Node execution); trunk browser-demo wiring below is the project shape, see companions/ -->
```rust
// Cargo.toml: wasm-bindgen = "0.2", web-sys = "0.3" (features as needed)
// lib.rs:
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
pub fn greet(name: &str) -> String { format!("hello from Rust, {name}!") }
// index.html: <script type="module"> import init, {greet} from "./pkg.js"; … </script>
// build: trunk build --release   (cargo install trunk)
fn main() {}
```

**Build:** interactive widget (button → Rust fn → DOM update); deploy the `dist/` output (GitHub Pages). README links the live demo.
**Checkpoint:** demo loads with no console errors; Rust fn is unit-tested natively first.

### 12.16 Project: Embedded Blink + Sensor

**Idea:** `embedded-hal` + cross-compile (`thumbv7em-none-eabihf`) + `probe-rs`: blink an LED, read a sensor, log over RTT/defmt. Needs real hardware — no board, no fake.

```powershell
rustup target add thumbv7em-none-eabihf
cargo install probe-rs-tools   # once
cargo embed                    # or probe-rs run (per board crate docs)
```

**Try it:** on-target `panic!` handler + `defmt` log line visible in the probe output; photo/screenshot in README.
**Gotcha:** `std` does not exist here — `core`+`alloc` only; heapless collections (LIBRARIES §16).
**Checkpoint (Unit 12 gate — portfolio):** published crate (12.12) + track capstone (12.9–12.15, one) both shipped with tests/CI/docs/README; workspace of 12.7 green.

---

**Next:** [Unit 13 — Drills & Interview Gauges](u13-drills-gauges.md) ·
Ladder: [`PROJECTS.md`](../PROJECTS.md) #41–50