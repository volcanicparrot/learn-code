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

— MCQ [B] ★.** Your candidate's CLI does age intake with 13.1's
`parse_age` (`trim` → empty check → `parse::<u32>` → `u8::try_from`,
distinct "not a number" vs "age out of range" messages). On the whiteboard
he fills the row for `"+21"`, `"1_0"`, `"0x10"`, `"-1"`. Which row is right?

A. `"+21"→Err(not a number)`, `"1_0"→Ok(10)`, `"0x10"→Ok(16)`,
`"-1"→Err(age out of range)`
B. `"+21"→Ok(21)`, `"1_0"→Ok(10)`, `"0x10"→Err(not a number)`,
`"-1"→Err(age out of range)`
C. `"+21"→Ok(21)`, `"1_0"→Err(not a number)`, `"0x10"→Err(not a number)`,
`"-1"→Err(not a number)`
D. All four are `Err(age is required)`

<details>
<summary>Answer</summary>

MCQ [B] ★ — C.** Probed (MGR-P1): `"+21"→Ok(21)` (leading `+`
accepted), `"1_0"→Err("not a number: \"1_0\"")`, `"0x10"→Err(not a
number)`, `"-1"→Err(not a number)` for `u32` (parse failure, never
reaches the `u8::try_from` range check; `"300"→Err("age out of
range: 300")`, `""→Err("age is required")`). ★ B is the Python trap
(`int("1_0")` succeeds) + Java-range trap; D tests whether he read the
empty-check. Interview line: syntax and range are different `Err`
paths by design.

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

— Predict [A] ★ †.** Whiteboard, no compiler: 13.2's `main` runs on
`data = [3, 1, 4, 1, 5, 9, 2, 6]` (evens via `filter`, `total` via `sum()`
over `data.iter()`, `(small, big)` via `partition(|n| *n < 5)`, `joined`
via `map(to_string).join(",")`). Write the exact stdout line. I will then
ask you to reproduce it with the turbofish form instead of the annotation.

<details>
<summary>Answer</summary>

Predict [A] ★ † —** `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1,
2] big=[5, 9, 6] joined=4,2,6` (MGR-P2, exact stdout). ★ traps:
`partition(|n| *n < 5)` places 2 in `small`; `sum()` over `&i32` is
legal (`Sum<&i32>`) — "compile error" answers fail. Turbofish:
`collect::<Vec<i32>>()` ≡ annotation `let evens: Vec<i32>` (asked
orally; either accepted, inability to produce both = −1 band).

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

— Fix [B] ★.** Your candidate demos this borrow gauntlet item and
calls it "just an alias, like Java":

```text
let mut s = String::from("hello");
let head = &s[0..2];
s.clear();
println!("{head}");
```

Name the error code and the message's first clause, then give the minimal
fix that keeps the print working. One sentence on why the Java instinct
fails here.

<details>
<summary>Answer</summary>

Fix [B] ★ —** `error[E0502]: cannot borrow 's' as mutable
because it is also borrowed as immutable` at `s.clear()` (MGR-P16).
Minimal fix keeping the print: own the slice first —
`let head = s[0..2].to_string();` (or copy the needed chars/len before
clearing; printing before `clear()` also passes if he states the
reordering). ★ Java fails because `&s[0..2]` is not an alias handle —
it is a checked borrow whose lifetime forbids `&mut` use while live;
the compiler, not a reference counter, enforces it. Naming E0502
without the own-before-mutate fix = half credit.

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

— Write-3 [A] ★.** In exactly 3 sentences: (1) verdict on this
design — `trait Handler { fn handle<T>(&self, x: T); }` stored as
`Vec<Box<dyn Handler>>` for a plugin registry; (2) the compiler-level
reason it cannot work, with the error code; (3) your redesign that keeps
runtime registration *and* a generic internal API.

<details>
<summary>Answer</summary>

Write-3 [A] ★ — model.** "(1) Rejected as written: a generic
method cannot populate a vtable, so `Box<dyn Handler>` cannot be
formed. (2) `error[E0038]: the trait 'Handler' is not dyn compatible`
(MGR-P4) — a vtable needs concrete signatures; a generic method would
need one slot per `T`, unbounded. (3) Close the trait for dispatch
(registry-facing methods concrete — `&self`-only signatures), and keep
generics where they belong: generic helper/free functions over
concrete handler types at compile-known call sites; if handlers must
be heterogeneous *and* generic internally, use an enum/`dyn` enum
dispatch or a macro-generated concrete wrapper per plugin." ★ trap:
reciting "vtable needs concrete signatures" without the
unbounded-instantiations *why* (the lesson key's own marking rule,
`u13:203-205`) earns 2/3 max.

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

— MCQ [B] ★.** A JS-heavy candidate writes your async service.
Which pairing can he defend line-by-line?

A. A Rust future starts running when created, like a JS `Promise`
executor; `Pending` without a wake is busy-loop re-polled;
`std::future::block_on` drives it in std.
B. A Rust future that hits `Pending` panics unless woken; a
`MutexGuard` held across `await` fails *at the await line*.
C. An unpolled Rust future runs its body on drop; JS async functions
are lazy exactly like Rust futures.
D. A JS `Promise` executor runs synchronously at construction; a Rust
future is inert until polled; `Pending` with no wake ever registered
hangs because nothing re-polls it.

<details>
<summary>Answer</summary>

MCQ [B] ★ — D.** JS `Promise` executors and async bodies run
synchronously to the first await; Rust futures are inert until polled
(MGR-P5: create → `Pending` → `Ready(2)` on manual polls);
`Pending` without a wake is never re-polled (hang, not busy-loop);
`std::future::block_on` does not exist — `error[E0425]` (MGR-P5b).
★ B fails twice: no panic, and the `MutexGuard: !Send` failure
surfaces at the future's `Send` bound, not the `await` line (fix:
scope/drop the guard before the await, or `tokio::sync::Mutex`).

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

— Predict [A] ★ †.** Candidate's error enum compiles in his head:

```text
#[derive(Debug)]
enum StoreErr { Missing(String), Io(std::io::Error) }
impl std::error::Error for StoreErr {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { StoreErr::Io(e) => Some(e), StoreErr::Missing(_) => None }
    }
}
impl From<std::io::Error> for StoreErr {
    fn from(e: std::io::Error) -> Self { StoreErr::Io(e) }
}
fn main() {
    let e: StoreErr = std::fs::File::open("nope.txt").unwrap_err().into();
    println!("{}", e);
}
```

Predict: compiles, or fails — give the error code and the trait the
compiler says is missing. Which of the three impls present would he
wrongly blame first in an interview?

<details>
<summary>Answer</summary>

Predict [A] ★ † — fails E0277, missing `Display`.** Probed
(MGR-P6b): `error[E0277]: 'StoreErr' doesn't implement
'std::fmt::Display'` — `Error` requires `Display` as a supertrait, so
the `impl Error` itself is ill-formed before `println!` is reached.
The `From` impl is present and correct; the `source()` override is
irrelevant to the failure. ★ He blames `source()`/`From` — the two
impls that are fine — because 13.6's lesson narrative centres them.
Distinguish from the sibling trap (no `From` → E0277 at `?`,
MGR-P6a): same code, different line, different missing impl. Naming
the wrong E0277 site = fail.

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

— Fix [B].** Candidate's recorded teach-back contains: "`String`
assignment copies the text like a Java `int`, and `&s` hands the callee
ownership so it can modify the original." Rewrite his two sentences
correctly (≤2 sentences), naming move, shared borrow, and mut borrow
precisely. This is scored 0–2 on the 13.7 rubric: what does a 2 require
that the original lacks?

<details>
<summary>Answer</summary>

Fix [B] — model.** "`String` is non-`Copy`: assignment *moves*
ownership (the source becomes unusable — probed partial-move E0382,
MGR-P14), it does not copy text like a Java `int`. `&s` is a shared
borrow — read-only, zero ownership transferred; only `&mut s` grants
exclusive mutation, and only while no other borrow lives." Rubric 2
requires all three mechanisms named *plus* the failure case (move →
use-after-move E0382; live shared borrow blocks `&mut` → E0502);
the mechanism list alone = 1. This is the anchored 0/1/2 reading
15.7's key proposes but 13.7's lesson text never states.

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

— Write-3 [A].** Candidate: "`cargo test` is green — code review
done." Write the 3 lines you put in `REVIEW.md`: three commands
`cargo test` does not run for him, exact flags, and what each turns red
that tests leave green. Line 3 must name where the evidence lives.

<details>
<summary>Answer</summary>

Write-3 [A] — model lines.** (1) `cargo clippy --all-targets --
-D warnings` — lint violations become errors; CI red with tests
green. (2) `cargo fmt --check` — formatting drift fails the gate;
tests cannot see it. (3) Evidence: break-a-doctest probe /
`cargo test --doc` with README wired via `include_str!`, logged with
command + exit code in `REVIEW.md` in the repo (or PR description) —
 "`cargo test` green" alone proves none of the three ran.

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

— MCQ [B] ★.** Kata 1 (CSV summariser), first attempt:
`line.split(',').collect()`. Hidden tests include quoted fields. On
`a,"b,c",d` and on quoted-fields generally, which prediction is correct?

A. 4 fields — `["a", "\"b", "c\"", "d"]`; naive split breaks quoted
commas, so the spec must either adopt a real CSV decision or scope
quotes out explicitly.
B. 3 fields — `split` respects quotes; kata gate met if his tests pass.
C. Compile error — `split` requires a `char` pattern.
D. 3 fields in Rust but 4 in JS `split(',')` — a language difference.

<details>
<summary>Answer</summary>

MCQ [B] ★ — A.** Probed (MGR-P7): `"a,\"b,c\",d".split(',')`
→ `n=4 ["a", "\"b", "c\"", "d"]`. Rust `split` is a dumb separator
split, exactly like JS — D invents a language difference that does
not exist. ★ Manager point he must voice: with quoted-field hidden
tests, every naive-split kata fails; the fix is a spec decision
(recorded in the kata README) — real CSV parser or quotes explicitly
scoped out — before the clock argument starts.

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

— Predict [A] ★ †.** 30-second diagnosis, clock running:

```text
enum Mode { On, Off }
fn describe(m: Mode) -> &'static str {
    match m { Mode::On => "on" }
}
fn main() { println!("{}", describe(Mode::Off)); }
```

Predict: compiles or fails (primary error code), and quote what the
compiler's first diagnostic/note tells you to do. Name the protocol step
this tests.

<details>
<summary>Answer</summary>

Predict [A] ★ † — fails E0004.** Probed (MGR-P10):
`error[E0004]: non-exhaustive patterns: 'Mode::Off' not covered`,
note proving `Mode` is exhaustive-enumerable and `Off` is the missing
arm. Fix is adding the arm (or `_` only with a stated reason — `_`
hides future variants and loses the point in my marking). Protocol
step tested (11.10/13.10): read first diagnostic block + span, then
`help:`/notes, fix, verify with `--explain E0004` — within the
2-minutes-per-error budget the Idea actually prints (`u13:446-447`),
whatever the 30-second title claims (see §3).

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

— Fix [B] ★.** Candidate's portfolio README states: "We yanked
v0.1.1 and deleted it from crates.io, so every user's old lockfile
automatically updated to v0.1.2." Rewrite the claim correctly (≤2
sentences) and name the consumer command that actually moves a lockfile.
Why does this sentence, as printed, worry me as a hiring manager?

<details>
<summary>Answer</summary>

Fix [B] ★ — model.** "A yanked version is removed from the
index for *new* resolutions only; it remains downloadable under
existing lockfiles and is never deleted. Consumers move only when
they re-resolve — `cargo update -p <crate>` (and commit the new
`Cargo.lock`) — to a non-yanked version; yank is reversible with
`cargo yank --undo`." ★ Manager read: a candidate who believes
publishing actions silently rewrite consumers' lockfiles will
mishandle a real release incident; the sentence is a judgement tell,
not a typo.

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

— Write-3 [A] ★.** I am your portfolio defence panel. Write the
3-line opening skeleton of *your* defence: (1) problem in one line with
a measured pain; (2) the one design choice (dispatch, errors, or
concurrency) you will defend hardest, with its cost; (3) one honest
limitation with checkable evidence (bench number, bug, or missing test).
Each line needs a noun I can verify.

#### Unit 15 — Graduation

<details>
<summary>Answer</summary>

Write-3 [A] ★ — model shape (any honest instantiation).**
(1) "Problem: <service> pays <measured pain: e.g. 40 ms p50 dispatch
 overhead / N duplicate parsers> because <prior tool> does <X>."
(2) "Hardest choice: `dyn` at the plugin boundary — cost: one vtable
call + boxing per request — because handlers register at runtime;
generics everywhere cannot form a registry (E0038)." (3) "Limitation:
async tracing unimplemented — zero spans, `grep -rn 'tracing::span'`
= 0 hits — planned via <named layer> by <date>." Each line needs its
checkable noun (number/file/command); adjectives earn nothing.

</details>
---

**Next:** [Unit 14 — Track Primers](u14-track-primers.md) ·
Ladder: [`../PROJECTS.md`](../PROJECTS.md)