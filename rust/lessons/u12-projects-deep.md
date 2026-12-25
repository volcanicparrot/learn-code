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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.1.
**Build:** stdin loop (EOF-safe, 1.14) calling `convert`; ≥4 tests incl. both directions + both error kinds.
**Checkpoint:** no `unwrap` outside tests/`main`; errors name the bad token.


**Quick check** (try it before peeking):

Temperature converter [Fix · A★]**
The starter `convert` accepts `"NaN c"`, `"inf c"`, and `"100 c extra"`, and reports `"100c"` as `BadUnit("missing")`. Rewrite the validation portion so: non-finite numbers are `BadNumber`, extra tokens are rejected, and `"100c"` is not blamed on a missing unit.

<details>
<summary>Answer</summary>

**
```text
let toks: Vec<&str> = input.split_whitespace().collect();
if toks.is_empty() { return Err(TempErr::Empty); }
if toks.len() != 2 { return Err(TempErr::BadUnit(input.trim().into())); }
let n: f64 = toks[0].parse().map_err(|_| TempErr::BadNumber(toks[0].into()))?;
if !n.is_finite() { return Err(TempErr::BadNumber(toks[0].into())); }
```
Probe of the starter: `"NaN c"` → `Ok("NaNF")`, `"inf c"` → `Ok("infF")`, `"100 c extra"` → `Ok("212.0F")`, `"100c"` → `Err(BadUnit("missing"))`. Token-count-first ordering fixes the misattributed error; `is_finite` closes the f64 parse hole (`"1e3 c"` remains legitimately accepted). ★

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.2.
**Build:** compare against `wc`/`wc -w` on three fixtures (empty, unicode, CRLF); README table.
**Checkpoint:** missing file = usage error exit 1, never a backtrace.


**Quick check** (try it before peeking):

Word counter [Write-3 · A]**
Given `let text = String::from("héllo\r\nwörld\n");`, write ≤3 lines printing `words chars bytes` in the `wc` sense (bytes = `wc -c`), and state the three numbers.

<details>
<summary>Answer</summary>

**
```text
println!("{} {} {}",
    text.split_whitespace().count(),
    text.chars().count(),   // wc -m (chars)
    text.len());            // wc -c (bytes)
```
Output: `2 13 15` (probe-verified: é/ö are 2-byte chars; `\r` counts as a char/byte).

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.3.
**Build:** then redo with the `csv` crate (`cargo add csv`, FRAG wiring in LIBRARIES §1) — same output, less hand code. README compares.
**Checkpoint:** malformed rows skipped *and counted* in a `skipped: N` line.


**Quick check** (try it before peeking):

CSV summariser [MCQ · A]**
`summarize` as written handles the malformed rows `"bogus-row"` and `"x,zz"` by:
A. Counting them and returning the count alongside the map.
B. Silently skipping them; the `HashMap`-only return type cannot report them.
C. Panicking on the parse.
D. Treating the header row as data.

<details>
<summary>Answer</summary>

B.** `summarize` `continue`s past both bad rows and returns only `HashMap<String, i64>` — the skipped count is unrepresentable without changing the signature (the Build checkpoint implicitly requires that redesign; the lesson never says so).

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.4.
**Build:** point it at a real 10k-line log (generate one); benchmark vs the manual-index version (7.9 Criterion table in README).
**Checkpoint:** one pipeline, zero `for i in 0..len` loops, streaming (no whole-file `read_to_string`).


**Quick check** (try it before peeking):

Log analyser [Predict · A★]**
With the lesson's `top_errors` (count-only sort) over `"INFO boot\nERROR net: timeout\nERROR db: locked\nERROR net: reset"`, exact stdout (2 lines)? And would the answer be stable across runs if `net` and `db` both counted 2?

<details>
<summary>Answer</summary>

**
```
net: 2
db: 1
```
Probe-verified (distinct counts → fully determined). **No**, it would not be stable with tied counts: probe across 6 runs rotated `db/io/net` orders (all `2`) because HashMap iteration order feeds a count-only sort with no tiebreak. ★

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.5.
**Build:** add/load commands (`add <cat> <cents> <note>`, `list`), file persistence, ≥3 tests. Exit codes: usage errors → 2, IO → 1 (document them).
**Checkpoint:** money in integer cents end-to-end — no float sums anywhere.


**Quick check** (try it before peeking):

Expense tracker [Fix · B]**
Replace `println!("{cat}: ${:.2}", cents as f64 / 100.0);` with integer-only formatting. Your fix must print `-450` cents as `-$4.50` and `5` as `$0.05`.

<details>
<summary>Answer</summary>

**
```text
println!("{cat}: {}{}.{:02}",
    if cents < 0 { "-$" } else { "$" },
    cents.unsigned_abs() / 100,
    cents.unsigned_abs() % 100);
```
Probe-verified formatting: `1299 -> $12.99`, `-450 -> -$4.50`, `5 -> $0.05`, `0 -> $0.00`. (Beware `div_euclid`/`rem_euclid` on negatives: `-1299` → `-13` + `1` ⇒ `-13.01` — wrong sign placement.)

</details>

### 12.6 Project: Bank Account (Invariants)

**Idea:** struct + methods where invariants are *types*: balance never negative, withdraw returns typed errors, transfer is atomic-or-nothing **provided both operations are checked** — plain `+=` can overflow mid-transfer (debit done, credit panics/wraps: verified `a=9, b=i64::MAX` after a panic). The version below credit-checks first; try the naive two-line version and watch it break.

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
        if amt <= 0 { return Err(BankErr::BadAmount(amt)); }
        if amt > self.cents { return Err(BankErr::Insufficient { have: self.cents, want: amt }); }
        // pre-flight BOTH sides (verified trap: naive withdraw-then-+= debits, then credit overflows)
        to.cents = to.cents.checked_add(amt).ok_or(BankErr::BadAmount(amt))?;
        self.cents -= amt;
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

**Do it now (60 seconds, before scrolling):** failed transfer leaves *both* balances unchanged — test it.
**Checkpoint:** invariant list in README + a test per invariant.


**Quick check** (try it before peeking):

Bank account [Write-3 · A★]**
Write ≤3 lines for `deposit`'s mutation step that reject `amt <= 0` *and* refuse an overflowing balance without mutating `self.cents` on failure. (You may assume a suitable error variant exists or name one.)

<details>
<summary>Answer</summary>

**
```text
if amt <= 0 { return Err(BankErr::BadAmount(amt)); }
self.cents = self.cents.checked_add(amt).ok_or(BankErr::Overflow)?;
Ok(())
```
Probe of the starter's unchecked version: transfer into a maxed account panics *after* debiting (`a=9`, `b=i64::MAX` unchanged) in debug, and wraps to a negative balance in release — "atomic-or-nothing" and "never negative" both fail. `checked_add` on *both* the debit-credit pair (or pre-checking the credit side before `withdraw`) is the invariant-preserving shape. ★

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.7.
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


**Quick check** (try it before peeking):

To-do workspace [MCQ · A]**
`complete_line(&mut list, idx) -> bool` returns `false` in two different situations:
A. Out-of-bounds index and already-`done` line — indistinguishable to the caller.
B. Out-of-bounds and empty-title.
C. It returns `false` only on parse errors.
D. `bool` here fully encodes the error.

<details>
<summary>Answer</summary>

A.** `list.get_mut(idx)` → `None` (out of bounds) and `Some(line)` not starting with `"open|"` (already done) both fall into `_ => false`. The caller cannot distinguish "no such task" from "already completed" — the typed-error promise in the Idea line is not kept by a `bool`.

</details>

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

**Do it now (60 seconds, before scrolling):** rayon version (`par_iter().map(count).sum()`) behind a feature flag; Criterion table serial/scoped/rayon in README.
**Gotcha:** threads for CPU work < file count just add overhead — measure the crossover.
**Checkpoint:** scoped version borrows the text (no `Arc` needed) — say why.


**Quick check** (try it before peeking):

Parallel word counter [Predict · A★]**
Run the lesson's scoped-thread starter verbatim (it prints `words={total}`). Exact stdout?

<details>
<summary>Answer</summary>

** `words=801` (probe-verified running the starter verbatim; probe also showed 9 chunks). Why not 900: `"the quick … dog".repeat(100)` concatenates without a trailing space, merging `dog`+`the` into `dogthe` at all 99 seams — 900 − 99 = 801 tokens. ★ The lesson never states the expected total.

</details>

### 12.9 Project: Async HTTP Client

**Idea:** 5.9's pinned wiring, completed to an N-URL client: the shape below is *sequential* (honesty: one loop, one URL at a time) — your Build step makes it concurrent; per-request timeout, failures listed not fatal.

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.9.
**Build:** bounded concurrency (`Semaphore`, 8.8) + `join_all` (`futures`); print a summary table. C-compiler prerequisite from 5.9 applies.
**Checkpoint:** one bad URL never kills the run; timeout per request, not global.


**Quick check** (try it before peeking):

Async HTTP client [Fix · A]**
The starter awaits each URL inside a plain `for` loop. Rewrite the fetch loop so the requests run concurrently with a bounded limit of 8, keeping the per-request 5-second timeout and the three-way outcome reporting.

<details>
<summary>Answer</summary>

**
```text
let client = reqwest::Client::new();
let sem = Arc::new(Semaphore::new(8));
let futs = urls.iter().map(|url| {
    let (client, sem) = (client.clone(), sem.clone());
    async move {
        let _permit = sem.acquire_owned().await.unwrap();
        match timeout(Duration::from_secs(5), client.get(*url).send()).await {
            Ok(Ok(resp)) => println!("{url} -> {}", resp.status()),
            Ok(Err(e)) => eprintln!("{url} failed: {e}"),
            Err(_) => eprintln!("{url} timed out"),
        }
    }
});
futures::future::join_all(futs).await;
```
(FRAG — reqwest/futures wiring per the lesson's Build note; not compiled in this review.) The starter's plain `for … await` is sequential despite the "concurrently" Idea line. Note the 5 s timeout still covers only `send()`, not body reads.

</details>

### 12.10 Project: TCP Echo Server

**Idea:** tiny async TCP server: accept loop + per-connection spawned tasks, echo lines back. Graceful shutdown on Ctrl+C is your Build step (14.8: `tokio::signal::ctrl_c()` races the accept loop) — the shape below runs until aborted.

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.10.
**Build:** test with two clients (`nc`/PowerShell `TcpClient`); add a max-connections semaphore (8.8).
**Checkpoint:** serves 2 clients concurrently; disconnect of one doesn’t kill the accept loop.


**Quick check** (try it before peeking):

TCP echo server [Write-3 · A]**
Rewrite the accept loop's head in ≤3 lines so Ctrl+C breaks the loop gracefully (instead of running until aborted), while accepted connections still spawn their echo tasks.

<details>
<summary>Answer</summary>

**
```text
tokio::select! {
    conn = listener.accept() => { let (sock, _) = conn?; tokio::spawn(echo(sock)); }
    _ = tokio::signal::ctrl_c() => break,
}
```
As an accept-loop head inside `loop { … }`. The lesson's code has no signal handling at all (§1/§12.10); `conn?` here still propagates accept errors — a production loop would log-and-continue, which is a fine discussion point.

</details>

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

**Do it now (60 seconds, before scrolling):** add `Rect` (two numbers) — parse signature change is the lesson.
**Checkpoint:** parse errors are typed; unknown shape never panics.


**Quick check** (try it before peeking):

Shape engine [MCQ · A★]**
Under the starter `parse`, `parse("circle -1")` yields:
A. `Err(BadNumber("-1"))`
B. `Ok` circle of radius `-1` (area ≈ 3.14)
C. A panic in `area()`
D. `Err(Unknown("circle"))`

<details>
<summary>Answer</summary>

B.** Probe of the starter's `parse` verbatim: `"circle -1" -> Ok(3.141592653589793)`, `"square -2" -> Ok(4.0)`, `"circle NaN" -> Ok(NaN)`. Negative and non-finite dimensions are accepted; no `BadNumber` fires because `-1`/`NaN` parse fine as `f64`. ★

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.12.
**Build:** `cargo new --lib`, `#![warn(missing_docs)]`, README+CHANGELOG, `cargo publish --dry-run` green in CI, then publish. MSRV pinned.
**Checkpoint:** docs.rs page builds; README has a doctest that passes.


**Quick check** (try it before peeking):

Micro-crate [Predict · A★]**
Using the lesson's `fmt_bytes` verbatim, exact outputs for `fmt_bytes(1_048_575)` and `fmt_bytes(u64::MAX)`?

<details>
<summary>Answer</summary>

**
```
1024.0 KiB
16384.0 PiB
```
Probe-verified (with the `n ->` prefix in the probe). `1_048_575` is 1023.999… KiB: the promotion loop stops below 1024.0, then `{:.1}` rounds the display up to `1024.0` instead of promoting to MiB. `u64::MAX` exhausts the 6-entry unit table at PiB. ★

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.13.
**Build:** invariant table in README (per `unsafe` block: what/why/how); `cargo +nightly miri test` on the Rust-side parts (8.4).
**Checkpoint:** every `unsafe` block names its guarantee; no raw calls leak into `main`.


**Quick check** (try it before peeking):

FFI wrapper [Fix · A★]**
`checked_abs(x: i32) -> i32` calls C `abs_int` (`x < 0 ? -x : x`). For which input is this UB, and rewrite the wrapper's signature/guard so the Rust side actually checks it.

<details>
<summary>Answer</summary>

** `x == i32::MIN`: C's `-x` overflows `int` (UB), so the "checked" name is false advertising. Honest wrapper:
```text
pub fn checked_abs(x: i32) -> Option<i32> {
    let v = x.checked_abs()?;
    // SAFETY: v >= 0 fits i32; abs_int is pure and total on non-negative inputs.
    Some(unsafe { abs_int(v) })
}
```
(Or simply return `x.checked_abs()` and delete the FFI — a legitimate answer if the point is the guard.)

</details>

### 12.14 Project: Web API (One Framework + One DB)

**Idea:** the narrowed ROADMAP track: *one* framework (`axum` **or** `actix-web`), *one* DB (`sqlx` **or** `diesel`), parameterized queries only, hashed passwords (argon2), migrations, tracing. Shape only — you wire the real thing.

<!-- SNIP:FRAG — companion-verified parts: companions/async-web (axum app + sqlx sqlite binds executed separately); full wired API below is the project shape, see companions/ -->
```rust
// Cargo.toml: axum = "0.8", tokio = { version = "1", features = ["full"] }
//             sqlx = { version = "0.8", features = ["runtime-tokio", "tls-rustls", "sqlite"] }
// Router sketch (parameterized queries ONLY):
//   .route("/users/{id}", get(|Path(id): Path<i64>, State(pool): State<Pool>| async move {
//       sqlx::query("SELECT id, name FROM users WHERE id = ?").bind(id).fetch_optional(&pool).await
//   }))
fn main() { println!("wire axum+sqlx per LIBRARIES §5/§7 — see README steps"); }
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.14.
**Build:** CRUD + auth (argon2 hashes, no plaintext passwords), migrations via sqlx-cli, `tracing` spans on handlers, integration tests with a temp DB. Prerequisite primer (SQL/schema) written first.
**Checkpoint:** grep your code: zero string-formatted SQL; zero stored passwords in plaintext.


**Quick check** (try it before peeking):

Web API [Write-3 · A★]**
Write ≤3 lines registering `GET /users/<id>` on axum **0.8** with a parameterized sqlx query. (The lesson's sketch will not survive first boot — yours must.)

<details>
<summary>Answer</summary>

**
```text
.route("/users/{id}", get(|Path(id): Path<i64>, State(pool): State<Pool>| async move {
    sqlx::query("SELECT id, name FROM users WHERE id = ?").bind(id).fetch_optional(&pool).await
}))
```
Probe on axum 0.8.9: `"/users/:id"` **panics at router construction** ("Path segments must not start with `:`… use `{capture}`"); `"/users/{id}"` answers `200` with `id=7` for `/users/7`. The `?` bind (vs formatting SQL) is what the checkpoint greps for. ★

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 12.15.
**Build:** interactive widget (button → Rust fn → DOM update); deploy the `dist/` output (GitHub Pages). README links the live demo.
**Checkpoint:** demo loads with no console errors; Rust fn is unit-tested natively first.


**Quick check** (try it before peeking):

Wasm demo [MCQ · B]**
For `#[wasm_bindgen] pub fn greet(name: &str) -> String`, which statement about the JS boundary is correct?
A. wasm-bindgen copies `&str`/`String` across the boundary; JS never holds a Rust reference.
B. JS receives a live reference to the Rust `String`.
C. Any `String` crossing requires manual `unsafe extern`.
D. The function can only be tested inside a browser.

<details>
<summary>Answer</summary>

A.** wasm-bindgen marshals `&str`/`String` by copying across the boundary (allocating on the other side); JS never retains a Rust reference, and simple conversions need no `unsafe`. Pure logic like `greet` is also callable from native `cargo test`.

</details>

### 12.16 Project: Embedded Blink + Sensor

**Idea:** `embedded-hal` + cross-compile (`thumbv7em-none-eabihf`) + `probe-rs`: blink an LED, read a sensor, log over RTT/defmt. Needs real hardware — no board, no fake.

```powershell
rustup target add thumbv7em-none-eabihf
cargo install probe-rs-tools   # once
cargo embed                    # or probe-rs run (per board crate docs)
```


**Gotcha:** `std` does not exist here — `core`+`alloc` only; heapless collections (LIBRARIES §16).
**Checkpoint (Unit 12 gate — portfolio):** published crate (12.12) + track capstone (12.9–12.15, one) both shipped with tests/CI/docs/README; workspace of 12.7 green.

**Quick check** (try it before peeking):

Embedded [Predict · A★]**
For a `#![no_std]` lib crate (edition 2024):
```

**Do it now (60 seconds, before scrolling):** on-target `panic!` handler + `defmt` log line visible in the probe output; photo/screenshot in README.
text
pub fn make<'a>(s: &'a str) -> String { s.to_string() }
```
Name the first two compiler errors.

<details>
<summary>Answer</summary>

** Probe-verified (`--crate-type lib`, edition 2024): **E0425** "cannot find type `String` in this scope" and **E0599** "no method named `to_string` found for reference `&'a str`". Fix: `alloc::string::String` + `alloc::borrow::ToOwned` (with `extern crate alloc;`) — `core`'s prelude has neither. ★

---

</details>


---

**Next:** [Unit 13 — Drills & Interview Gauges](u13-drills-gauges.md) ·
Ladder: [`PROJECTS.md`](../PROJECTS.md) #41–50