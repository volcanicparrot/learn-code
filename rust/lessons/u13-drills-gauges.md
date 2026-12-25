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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.1.
**Gauge:** five inputs, five correct classifications, <15 min, zero `unwrap` outside tests/`main`.
**Checkpoint:** range error vs parse error — distinct messages? *(yes: out-of-range vs not-a-number)*


**Quick check** (try it before peeking):

Parse & Validate — MCQ [B] ★**
Using 13.1's exact `parse_age` (`trim` → empty check →
`parse::<u32>` → `u8::try_from`), which row is correct?
A. `"+21"→Err(not a number)`, `"1_0"→Ok(10)`, `"0x10"→Ok(16)`, `"-1"→Err(age out of range)`
B. `"+21"→Ok(21)`, `"1_0"→Err(not a number)`, `"0x10"→Err(not a number)`, `"-1"→Err(not a number)`
C. `"+21"→Ok(21)`, `"1_0"→Ok(10)`, `"0x10"→Err(not a number)`, `"-1"→Err(age out of range)`
D. All of `"+21"`, `"1_0"`, `"0x10"`, `"-1"` are `Err(age is required)`

<details>
<summary>Answer</summary>

· 13.1 MCQ [B] ★ — B.**
Probed exactly (Appendix A, P-131): `+21` parses (Rust integer parse
accepts a leading `+`, like JS `Number` and Python `int`), `1_0`
fails (Python accepts it — the transfer trap), `0x10` fails (JS
accepts hex), and `-1` fails as a *parse* error for `u32`, so it
reports "not a number", never reaching the range check. Leading
zeros (`021→21`) and surrounding-space trim are fine. Interview line:
syntax errors and range errors are different `Err` paths by design;
unify the *messages* for users, keep the paths distinct in code.

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.2.
**Gauge:** rewrite `for i in 0..v.len()` loops (incl. the mutating one that fails, 3.11/8) without notes.
**Checkpoint:** `collect` target inferred from annotation — state the turbofish alternative.


**Quick check** (try it before peeking):

Iterator Pipelines — Predict [B] †**
Predict the exact stdout of 13.2's `main` on `data = [3, 1, 4, 1, 5, 9, 2, 6]`.
A. `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1, 2] big=[5, 9, 6] joined=4,2,6`
B. `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1] big=[5, 9, 6, 2] joined=4,2,6`
C. `evens=[2, 4, 6] total=32 small=[3, 1, 4, 1, 2] big=[5, 9, 6] joined=2,4,6`
D. Compile error: `sum()` cannot sum `&i32` items

<details>
<summary>Answer</summary>

· 13.2 Predict [B] † — A.**
Probed stdout verbatim (P-132). `partition(|n| *n < 5)` puts `<5`
(including 2) in `small`; `sum()` over `&i32` works (`Sum<&i32>`),
so D is the JS-gut distractor. Annotation-vs-turbofish: either
`let evens: Vec<i32>` + `collect()` or `collect::<Vec<i32>>()` —
the lesson checkpoint's expected answer.

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.3.
**Gauge:** the two printed items exactly right (move ok / copy ok), then items 3–10 from Unit 13's exercise... see `exercises/` gauntlet file when present — until then, gauge = printed 2/2 + drop-order prediction (B then A) correct.
**Checkpoint:** The three E0502 fixes, from memory.


**Quick check** (try it before peeking):

Borrow Checker Gauntlet — Fix [A] ★**
```text
struct Pair { inner: String, count: i32 }
fn main() {
    let p = Pair { inner: "x".into(), count: 1 };
    let taken = p.inner;
    println!("{taken} {}", p.count);
    println!("{:?}", p.inner);
}
```
Name the error code + the minimal fix that keeps every print working.

<details>
<summary>Answer</summary>

· 13.3 Fix [A] ★.**
`error[E0382]: borrow of moved value: p.inner` — partial move kills
only `inner`; `p.count` stays usable (probed: the error points at
the re-borrow of `p.inner`, `count` print is legal). Minimal fix
keeping all prints: take a reference/clone for the first use, e.g.
`let taken = &p.inner;` (then print `{taken}`) or
`let taken = p.inner.clone();`. JS instinct (`const taken = p.inner`
aliases, `p.inner` still there) is exactly wrong — this is the
gauntlet's core prediction.

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.4.
**Gauge:** both dispatch forms working; one-paragraph tradeoff note (monomorphisation vs vtable) beside the code.
**Checkpoint:** Why can’t a generic-method trait be `dyn`? *(vtable needs concrete signatures – E0038)*


**Quick check** (try it before peeking):

Trait Design — Write-3 [A] ★**
In exactly 3 sentences: (1) what changes at the call site going from
`publish<T: Summarize>(item: &T)` to `publish_any(item: &dyn Summarize)`,
(2) why a trait with a generic method cannot be made `dyn`, (3) when
you would still pick generics for a backend service trait.

<details>
<summary>Answer</summary>

· 13.4 Write-3 [A] ★ — model (3 sentences).**
"(1) Generic dispatch monomorphises `publish` per concrete type
(compile-time, zero indirection, more code); `dyn` erases the type
behind one fat pointer and calls through a vtable (one code path,
runtime indirection, enables heterogeneous collections). (2) A
generic method would need infinitely many vtable slots — one per
`T` — so such traits are not dyn-compatible (E0038, probed).
(3) Keep generics for hot, leaf-level service traits where the
concrete types are known at compile time and inlining matters;
pay for `dyn` at plugin/registry boundaries." Marking: sentence 2
must say *why* (unbounded instantiations), not recite 13.4's
"vtable needs concrete signatures".

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.5.
**Gauge:** `Pending` without a wake = hang — explain; `MutexGuard` across await → fix named.
**Checkpoint:** `std::future::block_on`? *(doesn’t exist — runtime required)*


**Quick check** (try it before peeking):

Async Shapes — MCQ [A] ★**
Which pairing is correct?
A. JS `new Promise(exec)` runs `exec` on first `then`; a Rust future never polled sits `Pending`; `Pending` without wake is re-polled by busy-loop
B. JS `new Promise(exec)` runs `exec` synchronously; a Rust future never polled does nothing (no hang); `Pending` without a wake hangs because nothing re-polls it
C. JS async fn bodies are lazy like Rust futures; `Pending` without wake panics; a `MutexGuard` across `await` fails to compile at the `await` line
D. Both are lazy; unpolled Rust futures run on drop; `std::future::block_on` drives them in std

<details>
<summary>Answer</summary>

· 13.5 Async Shapes — MCQ [A] ★ — B.**
Node-probed JS eagerness vs Rust laziness (P-135/Node): Promise
executors and async bodies run synchronously to first await; Rust
futures are inert until polled (probed `Twice`: created → only the
lazy print; poll 1 `Pending`, poll 2 `Ready(2)`). Unpolled ≠ hung:
hanging requires being polled `Pending` with no wake ever
registered. `MutexGuard` is !Send: the probed failure is at the
`Send` bound (`future cannot be sent between threads safely`),
not the `await` line — fix by scoping/dropping the guard before
the await or using `tokio::sync::Mutex`. `std::future::block_on`
does not exist on rustc 1.100.1 (E0425 probed) — D's last clause is
the tell.

</details>

### 13.6 Drill: Error Architecture (20 min)

**Idea:** retrofit any earlier project: typed enum + `Display` + `Error` + an explicit `From` impl (below — without it, `?` on `std::io::Error` fails E0277; thiserror's `#[from]` is this same 3-line impl, generated) + source-chain test (8.5 rubric).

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
// The conversion `?` needs (thiserror #[from] generates exactly this):
impl From<std::io::Error> for StoreErr {
    fn from(e: std::io::Error) -> Self { StoreErr::Io(e) }
}
fn main() { println!("{}", StoreErr::Missing("x.txt".into())); }
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.6.
**Gauge:** per-variant rubric answered in writing (recoverable? source? message? retry?).
**Checkpoint:** `source()` returns what for wrapped IO errors? *(the inner error)*


**Quick check** (try it before peeking):

Error Architecture — Predict [B] †**
```text
#[derive(Debug)]
enum StoreErr { Missing(String), Io(std::io::Error) }
// Display + Error::source implemented as in 13.6; NO From impl
fn open_it() -> Result<String, StoreErr> {
    let _f = std::fs::File::open("nope.txt")?;
    Ok("ok".into())
}
```
Predict: compiles / fails (give code). If it compiled, what would
`open_it()`'s `source()` be on the error path?

<details>
<summary>Answer</summary>

· 13.6 Predict [B] † — fails E0277.**
Probed: `error[E0277]: ? couldn't convert the error to StoreErr …
the trait From<io::Error> is not implemented for StoreErr`. The
lesson snippet's missing `From` impl is the whole lesson. With
`impl From<std::io::Error> for StoreErr { fn from(e) -> Self {
StoreErr::Io(e) } }` added, it compiles; probed `Display` →
`io: The system cannot find the file specified. (os error 2)` and
`source()` → `Some("The system cannot find the file specified. (os
error 2)")`; `Missing` sources to `None`. (Calling `.source()`
needs `Error` trait in scope at the call site — else E0599.)

</details>

### 13.7 Gauge: Teach-Back (Ownership)

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.7.
**Idea:** the mastery test from 8.16, formalised: explain moves, borrows,
and trait objects to an imaginary beginner in ≤5 minutes each — aloud,
no notes. Record yourself; cringe is data.

**Rubric (self-score 0–2 each):**
1. Move vs copy with a `String`/`i32` pair + when to add `&`.
2. E0502 with the live-borrow example + three fixes.
3. `dyn` vs generics with the vtable sentence.
4. Drop order with the Guard example.
5. `?` conversion (`From::from`, which `?` calls) in one breath.

**Gate:** ≥9/10 with zero facts wrong. Anything 0 → redo that unit’s lesson, not the whole course.


**Quick check** (try it before peeking):

Teach-Back — Fix [B]**
A candidate says in teach-back: "`?` works via `Into`, so implement
`impl Into<StoreErr> for std::io::Error` and `?` will convert."
Rewrite the sentence correctly (one sentence) and name the impl the
learner must actually write for 13.6's `StoreErr`.

<details>
<summary>Answer</summary>

· 13.7 Fix [B] — model sentence.**
"`?` converts the error with `From::from(err)` into the function's
error type — implement `From<std::io::Error> for StoreErr` (Into is
the auto-derived converse; you never impl Into directly for this)."
One-breath teach-back version: "? calls From on the error; write
the From impl once, every `?` after that just works."

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.8.
**Gauge:** written review with ≥3 findings you then fix (no zero-finding self-reviews — you missed something).
**Checkpoint:** Review artefact lives where? *(PR description / REVIEW.md in repo)*


**Quick check** (try it before peeking):

Code Review — Write-3 [B]**
Write 3 lines: the three commands a reviewer runs that `cargo test`
does **not** run for you, each with its failure effect (what goes
red).

<details>
<summary>Answer</summary>

· 13.8 Write-3 [B] — model (3 lines).**
`cargo clippy -- -D warnings` — lint violations become errors, CI
red despite green tests. `cargo fmt --check` — formatting drift
fails the gate; tests can't see it. `cargo audit` / dependency
check (or `cargo msrv` matrix) — known advisories/MSRV breaks are
invisible to `cargo test`. Core sentence examiners want: "`cargo
test` runs none of clippy/fmt/audit."

</details>

### 13.9 Gauge: Timed Kata Set

**Idea:** three katas, 45 min total, blank files: (1) CSV summariser (12.3), (2) log pipeline (12.4), (3) bank transfer invariants (12.6). Speed + correctness both scored; correctness first.

<!-- SNIP:OK -->
```rust
fn kata_entry() -> &'static str { "kata: csv · logs · bank — 45 min, blank files, tests first" }
fn main() { println!("{}", kata_entry()); }
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.9.
**Gauge:** all three compile + tests pass; kata (2) uses zero index loops.
**Checkpoint:** Where did time go? Log it — that’s your next drill focus.


**Quick check** (try it before peeking):

Timed Kata Set — MCQ [A] ★**
Kata (1) CSV summariser, first attempt uses
`line.split(',').collect::<Vec<_>>()`. On input line `a,"b,c",d` and
on `"ERRERR"`-style quoted fields generally, predict:
A. 3 fields — split respects quotes; kata gate met if tests pass
B. 4 fields `["a", "\"b", "c\"", "d"]` — naive split breaks quoted commas; spec/tests must cover quoted CSV or explicitly scope it out
C. Compile error — `split` needs a `char` pattern
D. 3 fields in Rust, 4 in JS `split(',')` (language difference)

<details>
<summary>Answer</summary>

· 13.9 MCQ [A] ★ — B.**
Probed: naive `"a,\"b,c\",d".split(',')` → 4 fields
`["a", "\"b", "c\"", "d"]`. Rust `split` is a dumb separator split
exactly like JS `split(',')` (D is backwards). A kata whose hidden
tests include quoted fields fails every naive-split attempt; the
fix is either a real CSV parser decision (crate or state machine)
or an explicit spec line scoping quotes out. Timing aside (§3):
spec/tests first, then clock.

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.10.
**Gauge:** 5/5 diagnosed + fixed inside budget.
**Checkpoint:** First lines of every diagnostic, always? *(message + span, then helps)*


**Quick check** (try it before peeking):

30-Second Diagnosis — Predict [A] †**
```text
fn main() {
    let mut s = String::new();
    let _ = writeln!(s, "hi {}", 3);
    println!("{s}");
}
```
Predict: compiles / fails (give primary error code), and what the
compiler's first note tells you to do.

<details>
<summary>Answer</summary>

· 13.10 Predict [A] † — fails E0599.**
Probed: `error[E0599]: cannot write into String … note: must
implement fmt::Write … the method is available for String here`
(compiler names the missing trait). Fix:
`use std::fmt::Write;` (or `as _`) then it compiles/prints `hi 3`
(probed). Diagnosis skill being tested: read the note under the
span — the table in 13.10 is a mnemonic, not the method.

</details>

### 13.11 Gauge: Publish or It Didn’t Happen

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.11.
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


**Quick check** (try it before peeking):

Publish Gate — Fix [B] ★**
Fix this README claim: "We yanked v0.1.1, so every user on the old
lockfile was automatically moved to v0.1.2; the bad version is
deleted from crates.io." Rewrite it correctly and name the consumer
action that actually moves a lockfile.

<details>
<summary>Answer</summary>

· 13.11 Fix [B] ★ — model rewrite.**
"A yanked version is removed from the index for *new* resolutions
but remains downloadable by existing lockfiles and is never
deleted; users move when they re-resolve (`cargo update` /
regenerate-lockfile + update) to a non-yanked version such as
0.1.2." Consumer action: `cargo update -p <crate>` (with commit of
the new `Cargo.lock`) — probed-side support: `cargo yank --help`
shows yank is an index flag (reversible via `--undo`), lockfiles
unaffected.

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 13.12.
**Gate (Course complete — the one authoritative bar):** all Unit 13 gauges passed + the 8.16 artefact list (published crate + capstone + merged PR; 15.10 is an optional track note, not a fourth requirement) + teach-back ≥9/10. That — not pages read — is the 100% bar.

**Quick check** (try it before peeking):

Portfolio Defence — Write-3 [A]**
Write the 3-line skeleton of *your* defence opening: problem (1
line), the one design choice you will defend hardest (dispatch,
errors, or concurrency — name it and its cost), and one honest
limitation with its evidence (bench, bug, or missing test).

<details>
<summary>Answer</summary>

· 13.12 Write-3 [A] — model shape (any honest instantiation).**
Line 1 problem: "Backend CLI/config services need X; existing tools
do Y badly (cite one measured pain)." Line 2 choice+cost: "I chose
`dyn` dispatch at the plugin boundary — pays a vtable call and
boxing per request — because handlers must register at runtime;
generics everywhere would not compile as a registry." Line 3
limitation+evidence: "Async tracing is unimplemented: no spans in
the log pipeline (grep evidence / TODO-boundary), planned via
`tracing` layer X by <date>." Marking: each line needs a noun that
can be checked (number, file, command), mirroring 15.12's
"artefacts, never intentions".

</details>


---

**Next:** [Unit 14 — Track Primers](u14-track-primers.md) ·
Ladder: [`../PROJECTS.md`](../PROJECTS.md)