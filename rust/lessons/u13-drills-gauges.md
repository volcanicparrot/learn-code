# Unit 13 — Drills & Interview Gauges (12 micro-lessons)

> **Before you start:** Units 1–12. This unit is *deliberate practice*:
> timed drills per skill, plus the oral-defense gauges that turn
> “I read it” into “I can prove it”. Every drill is std-only unless
> marked. Gauges are pass/fail with answer keys — no vibes-based
> mastery. Ladder: [`PROJECTS.md`](../PROJECTS.md) · plan:
> [`ROADMAP.md` Appendix B](../ROADMAP.md).

---

### 13.1 Drill: Parse & Validate (15 min)

**Idea:** timed reps on the exact muscle every CLI needs: stdin/args →
trim → parse → typed error. No panics, no guessing, clock on.

<!-- SNIP:OK -->
```rust
fn parse_age(s: &str) -> Result<u8, String> {
    let t = s.trim();
    if t.is_empty() { return Err("age is required".into()); }
    let n: u32 = t.parse().map_err(|_| format!("not a number: {t:?}"))?;
    u8::try_from(n).map_err(|_| format!("age out of range: {n}"))
}
fn main() {
    for s in ["21", " 7 ", "", "abc", "300"] {
        println!("{s:?} -> {:?}", parse_age(s));
    }
}
```

**Gauge:** five inputs, five correct classifications, <15 min, zero `unwrap` outside tests/`main`.
**Checkpoint:** range error vs parse error — distinct messages? *(yes: out-of-range vs not-a-number)*

### 13.2 Drill: Iterator Pipelines (15 min)

**Idea:** replace five hand-written loops with pipelines from memory (4.17–4.18): filter/map/collect, fold sums, partition.

<!-- SNIP:OK -->
```rust
fn main() {
    let data = [3, 1, 4, 1, 5, 9, 2, 6];
    let evens: Vec<i32> = data.iter().copied().filter(|n| n % 2 == 0).collect();
    let total: i32 = data.iter().sum();
    let (small, big): (Vec<i32>, Vec<i32>) = data.iter().copied().partition(|n| *n < 5);
    let joined = evens.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",");
    println!("evens={evens:?} total={total} small={small:?} big={big:?} joined={joined}");
}
```

**Gauge:** rewrite `for i in 0..v.len()` loops (incl. the mutating one that fails, 3.11/8) without notes.
**Checkpoint:** `collect` target inferred from annotation — state the turbofish alternative.

### 13.3 Drill: Borrow Checker Gauntlet (20 min)

**Idea:** ten snippets, predict compile/fail *before* compiling (the 3.x gate, timed): move, copy, partial move, drop order, E0502 scope, E0505 move-blocked, E0515 return-local…

<!-- SNIP:OK -->
```rust
fn gauntlet() {
    // 1) move: ok   2) copy: ok   3) partial: inner ok, outer dead
    let s = String::from("x");
    let t = s;
    let n = 5;
    let m = n;
    println!("{t} {n} {m}");
    // 4) E0502: live slice + clear → ERR (see 11.1/3.10)
    // 5) E0505: move while borrowed → ERR (11.6)
    // 6) drop order: B then A (3.5)
}
fn main() { gauntlet(); }
```

**Gauge:** 10/10 predictions incl. drop order, <20 min.
**Checkpoint:** The three E0502 fixes, from memory.

### 13.4 Drill: Trait Design (20 min)

**Idea:** blank-file trait + two impls + dyn collection + generic free function, then argue dispatch choice in a comment block.

<!-- SNIP:OK -->
```rust
trait Summarize { fn summary(&self) -> String; }
struct Post { title: String, likes: u32 }
impl Summarize for Post {
    fn summary(&self) -> String { format!("{} ({} likes)", self.title, self.likes) }
}
fn publish<T: Summarize>(item: &T) { println!("PUBLISH: {}", item.summary()); }
fn publish_any(item: &dyn Summarize) { println!("PUBLISH: {}", item.summary()); }
fn main() {
    let p = Post { title: "hi".into(), likes: 3 };
    publish(&p);
    publish_any(&p);
}
```

**Gauge:** both dispatch forms working; one-paragraph tradeoff note (monomorphisation vs vtable) beside the code.
**Checkpoint:** Why can’t a generic-method trait be `dyn`? *(vtable needs concrete signatures – E0038)*

### 13.5 Drill: Async Shapes (20 min)

**Idea:** write the shapes by hand: a manual `Future`, a scope-the-guard fix, a `select!` sketch — then the tokio wiring block from memory (5.9 pinned versions).

<!-- SNIP:OK -->
```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
struct Twice(bool);
impl Future for Twice {
    type Output = i32;
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<i32> {
        if self.0 { Poll::Ready(2) } else { self.0 = true; Poll::Pending }
    }
}
fn main() { let _f = Box::pin(Twice(false)); println!("hand-rolled future created (lazy)"); }
```

**Gauge:** `Pending` without a wake = hang — explain; `MutexGuard` across await → fix named.
**Checkpoint:** `std::future::block_on`? *(doesn’t exist — runtime required)*

### 13.6 Drill: Error Architecture (20 min)

**Idea:** retrofit any earlier project: typed enum + `Display` + `Error` + `#[from]`-style conversion + source-chain test (8.5 rubric).

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
enum StoreErr { Missing(String), Io(std::io::Error) }
impl std::fmt::Display for StoreErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreErr::Missing(p) => write!(f, "not found: {p}"),
            StoreErr::Io(e) => write!(f, "io: {e}"),
        }
    }
}
impl std::error::Error for StoreErr {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { StoreErr::Io(e) => Some(e), StoreErr::Missing(_) => None }
    }
}
fn main() { println!("{}", StoreErr::Missing("x.txt".into())); }
```

**Gauge:** per-variant rubric answered in writing (recoverable? source? message? retry?).
**Checkpoint:** `source()` returns what for wrapped IO errors? *(the inner error)*

### 13.7 Gauge: Teach-Back (Ownership)

**Idea:** the mastery test from 8.16, formalised: explain moves, borrows,
and trait objects to an imaginary beginner in ≤5 minutes each — aloud,
no notes. Record yourself; cringe is data.

**Rubric (self-score 0–2 each):**
1. Move vs copy with a `String`/`i32` pair + when to add `&`.
2. E0502 with the live-borrow example + three fixes.
3. `dyn` vs generics with the vtable sentence.
4. Drop order with the Guard example.
5. `?` conversion (`Into`) in one breath.

**Gate:** ≥9/10 with zero facts wrong. Anything 0 → redo that unit’s lesson, not the whole course.

### 13.8 Gauge: Code Review (Self-Review)

**Idea:** review your capstone like a stranger: run the 8.5/7.14
checklists, `cargo clippy -- -D warnings`, `cargo fmt --check`,
`cargo test`, break-a-doc-test probe (7.13). Log findings as TODO
comments *with reasons* before fixing any.

<!-- SNIP:OK -->
```rust
// Self-review checklist (prints the gate):
fn review_gate() -> [&'static str; 6] {
    ["clippy -D warnings clean", "fmt --check clean", "tests incl. doc-tests",
     "no unwrap outside tests/main", "errors typed + sourced", "README: what/why/run/broke"]
}
fn main() { for c in review_gate() { println!("- [ ] {c}"); } }
```

**Gauge:** written review with ≥3 findings you then fix (no zero-finding self-reviews — you missed something).
**Checkpoint:** Review artefact lives where? *(PR description / REVIEW.md in repo)*

### 13.9 Gauge: Timed Kata Set

**Idea:** three katas, 45 min total, blank files: (1) CSV summariser (12.3), (2) log pipeline (12.4), (3) bank transfer invariants (12.6). Speed + correctness both scored; correctness first.

<!-- SNIP:OK -->
```rust
fn kata_entry() -> &'static str { "kata: csv · logs · bank — 45 min, blank files, tests first" }
fn main() { println!("{}", kata_entry()); }
```

**Gauge:** all three compile + tests pass; kata (2) uses zero index loops.
**Checkpoint:** Where did time go? Log it — that’s your next drill focus.

### 13.10 Gauge: The 30-Second Diagnosis

**Idea:** plant errors (11.10 protocol): E0308, E0382, E0502, E0599,
E0004. For each: first block → help → fix → `--explain` verify. Two
minutes per error, clocked.

<!-- SNIP:OK -->
```rust
fn diagnose(code: &str) -> &'static str {
    match code {
        "E0308" => "mismatched types: convert explicitly",
        "E0382" => "use after move: borrow/clone/return",
        "E0502" => "live borrow + mutation: scope/copy/restructure",
        "E0599" => "no method: trait import or typo",
        "E0004" => "non-exhaustive: add the missing arm",
        _ => "rustc --explain <code>",
    }
}
fn main() { for c in ["E0502", "E0599"] { println!("{c}: {}", diagnose(c)); } }
```

**Gauge:** 5/5 diagnosed + fixed inside budget.
**Checkpoint:** First lines of every diagnostic, always? *(message + span, then helps)*

### 13.11 Gauge: Publish or It Didn’t Happen

**Idea:** the externalised gate (8.12/7.15): crate live on crates.io,
docs.rs green, MSRV matrix in CI, CHANGELOG current, README doctest
passing. “Works on my machine” scores zero.

```powershell
cargo publish --dry-run
cargo publish
# verify: docs.rs page builds; cargo add <crate> in a fresh project works
```

**Gauge:** fresh-clone consumer test passes (someone else’s machine = a new temp dir here).
**Checkpoint:** Token handling? *(login once, never commit; yank bad versions, never delete)*

### 13.12 Gauge: Portfolio Defence

**Idea:** assemble the artefact list (8.16): published crate + capstone
+ 1–2 earlier projects + one merged upstream PR. Write the one-page
defence: problem, design choices (dispatch, errors, concurrency),
benchmarks, what broke and what you learned from each breakage.

<!-- SNIP:OK -->
```rust
fn defence_outline() -> [&'static str; 5] {
    ["problem in one line", "design: dispatch + errors + concurrency choices",
     "numbers: bench before/after", "breakage log: top 3 bugs + fixes",
     "next: one honest limitation"]
}
fn main() { for o in defence_outline() { println!("- {o}"); } }
```

**Gate (Course complete):** all Unit 13 gauges passed + 12.16 checklist green + teach-back ≥9/10. That — not pages read — is the 100% bar.

---

**Next:** [Unit 14 — Track Primers](u14-track-primers.md) ·
Ladder: [`../PROJECTS.md`](../PROJECTS.md)