# Wave 2 learner-simulation review — Units 10–12 (undergrad persona)

**Persona:** 19-year-old CS undergrad; Python/Java-strong, data-structures coursework done,
fast reader, competitive, wants interview/advanced value, skims filler. Rust-new but theory-strong.

**Method:** read `rust/lessons/u10-stdlib-tour.md`, `u11-error-clinic.md`, `u12-projects-deep.md`
in full; walked every lesson heading (38 total: U10×12, U11×10, U12×16). Semantics checked with
tiny probes compiled in a scratch dir **outside** the repo
(`C:\Users\DELL\AppData\Local\Temp\opencode\wave2-probes`, plus one axum crate probe in
`wave2-axum-probe`), `rustc/cargo 1.100.1`, edition 2024 (axum probe prepended the repo mingw64
bin to PATH). Lesson files were not edited.

**Verdict in one line:** the tour/clinic/project skeleton is well-shaped for this persona, but
Units 10–11 contain several *asserted-as-verified* claims that are flatly wrong on the pinned
compiler, and Unit 12's later projects over-promise (concurrency/shutdown/atomicity) what the
starter code does. An undergrad who trusts "(verified)" annotations and "(verified)" checkpoints
will learn wrong facts precisely in the lessons whose job is error literacy.

---

## 1. Filler / accuracy log (per heading)

Tags: **WRONG** = contradicted by a compiled probe on 1.100.1. **IMPRECISE** = missing qualifier
that changes the meaning. **SKIM** = this persona reads past it (CS1/CS2-redundant or no new decision).

### Unit 10 — `rust/lessons/u10-stdlib-tour.md`

**§10.1 `std::collections` Beyond HashMap**
- SKIM: basic container taxonomy is CS2 revision (priority queue, sorted map, deque are data-structures coursework). The Rust-specific delta (ring-buffer `VecDeque`, `Reverse` min-heap, BTree iteration order) is the only new material and is thin.
- IMPRECISE: "`VecDeque` (O(1) both ends …)" — no *amortized* qualifier; growth reallocates/copies in O(n). An undergrad who just did amortized analysis will flag this. `pop_front` on empty → `None` is correct. Probe confirmed the heap comment order: `pop=Some(3) peek=Some(2)`.

**§10.2 `std::env` (Args & Vars)**
- KEEP (for once): `args()` panic vs `args_os`, and "`set_var`/`remove_var` are `unsafe fn` in 2024" — probe confirmed E0133 on a safe call. This is genuinely new, interview-grade material.
- WRONG (bug in starter): `&path[..path.len().min(20)]` slices on a byte index — probe with a `€`-led string panics "end byte index 20 is not a char boundary". The lesson teaches the exact slicing bug §10.4 later warns about for CRLF. `current_dir().unwrap_or_default()` also silently yields an empty path on error.

**§10.3 `std::path` (`Path`/`PathBuf`)**
- MIXED: separator/`push` discipline is new for Python/Java students only at the edges; most of the tour is API listing. The absolute-wins `join` rule is the keeper.
- Verified correct and understated: probes show `Path::new("a").join("/abs")` → `"/abs"`, `join("\\abs")` → `"\\abs"`, `join("D:\\other")` → `"D:\\other"` on Windows — *rooted* (drive-relative) paths also replace, which the lesson never mentions. Also verified: `Path::new("a/b") == Path::new("a").join("b")` is `true`, but `a/b/../c != a/c` (`components()` keeps `ParentDir`) — a normalization trap the lesson omits.

**§10.4 `std::fs` + `std::io` (Files & Streams)**
- KEEP: `BufReader` streaming, `kind()` matching over error text — real decisions.
- **WRONG:** "**Gotcha:** `BufReader::lines()` strips `\n` but keeps `\r` on CRLF files — `trim_end()` when comparing." Probe (`"a\r\nb\r\nc\n"` through both `BufRead::lines` and `str::lines`) → `["a", "b", "c"]`. Both strip CRLF. The prescribed `trim_end()` workaround is unnecessary and teaches a false model of the iterator the student will use for years.

**§10.5 `std::process` (Child Processes)**
- MIXED: `output()` vs `status()` table is filler for anyone who has used subprocess; `status.code() = None` on signal kill is the one keeper.
- **WRONG:** "**Gotcha:** `output()` deadlocks if child floods stderr pipe while you only read stdout." Probe: self-spawning child writing 300,000 bytes to stderr under `output()` completed fine (`status=0 stdout_len=9 stderr_len=300000`) — `output()` drains both pipes concurrently. The deadlock shape is manual `Stdio::piped` + `wait()` before reading. As written, the lesson scares students off the safe API and doesn't teach the dangerous one. The parenthetical "(stdin docs)" is also garbled.

**§10.6 `std::time` (Duration/Instant)**
- SKIM: `Instant` vs `SystemTime` monotonicity is one fact, well known; the demo prints a tautology (`elapsed >= 1ms` after sleeping 1ms).
- IMPRECISE: "`Instant` never does [go backwards]" stated absolutely (platform monotonic clocks are the practical guarantee), and the actually-useful overflow surface is missing: unconstrained `Duration + Duration` *panics* on overflow while `checked_add` returns `None` (probe: `Duration::MAX.checked_add(1s)` → `None`; `from_secs(90).checked_mul(2)` → `Some(180s)`).

**§10.7 `std::convert` (`From`/`TryFrom`/`AsRef`)**
- KEEP: `From`/`Into` blanket impl and inference-from-context are real Rust-model upgrades over Java casts.
- IMPRECISE→misleading: "**Gotcha:** `From` must be lossless — widening only." This is a convention, not a language rule: probe `impl From<i32> for Small(u8) { Small(v as u8) }` compiles and silently maps 300→44. Stated as "must" with no enforcement note, a competitive reader will (correctly) distrust it. The demo struct `Meters(f64)` from `i32` is also a widening that happens to be exact, so the lesson never shows the failure mode it warns about.

**§10.8 `std::ops` (Traits Behind Operators)**
- SKIM: operator overloading exists in Python/Java-adjacent coursework; the Rust delta is just "traits exist". Short enough to tolerate.
- Minor: `Index` impl returning `&self.x`/`&self.y` panics on `i >= 2` — fine as honesty, but a `Vec2`-backed-by-enum would not satisfy the borrow checker, which is the interesting constraint and is skipped.

**§10.9 `std::marker` & `PhantomData`**
- KEEP in intent: variance/drop-check is exactly the advanced material this persona wants.
- **WRONG:** "**Try it:** drop `_marker` field — read E0392, restore it." Probe: the shown struct *without* `_marker` compiles and runs (`[1, 2, 3]`) because `slice: &'a [T]` already uses `T`. No E0392 occurs. The example is doubly broken: the marker is redundant decoration, so the one exercise meant to teach *why* `PhantomData` exists demonstrates nothing. A correct demo needs a struct whose only mention of `T` is the marker.

**§10.10 `std::any`, `std::error`, `std::panic`**
- MIXED: `catch_unwind`/`UnwindSafe` is keeper material; `type_name` is trivia.
- Buglet: `describe` prints `type_name::<i32>()` in the `None` branch regardless of the actual dynamic type — the "other" output lies about what it saw. Minor, but in a diagnostics lesson it's the wrong example to ship.

**§10.11 `std::num` & `std::cmp` (Numbers, Ordering)**
- KEEP: `Reverse` for min-heaps, `total_cmp` newtypes for floats — interview-useful.
- **WRONG:** "**Try it:** `NonZero::from` conversions (`u8 → NonZeroU8` panics on 0 as `From` — use `new`)." Probe: `NonZeroU8::from(5u8)` is E0308 on 1.100.1 ("expected `NonZero<u8>`, found `u8`" — the only `From` is the identity from `NonZero<T>`). There is no panicking `From<u8>`; `new` returns `Option`. The exercise sends students hunting for an API that does not exist.

**§10.12 `std::ffi` & `std::os` (Boundaries)**
- MIXED: `CString` vs `String` layout is keeper material; the platform-extras tour is skim.
- IMPRECISE: "`CString`/`CStr` (NUL-terminated, UTF-8-checked)". Probe: `CString::new(vec![0xffu8])` is *accepted* (`len=1`); UTF-8 is only checked later by `to_str()` (→ `Err(Utf8Error …)`). What `CString::new` checks is interior NUL (`"a\0b"` → `NulError`, probe-verified). As phrased, the claim is wrong for the byte-construction path students will actually use with `OsString` data.

### Unit 11 — `rust/lessons/u11-error-clinic.md`

**§11.1 E0507 — Cannot Move Out of Borrowed Content**
- KEEP: match ergonomics is core Rust reasoning.
- **WRONG (two hits):** (1) Fix text says ``let Point { x, y } = &p;`` — the ERR struct has fields `name`/`x`, there is no `y`. (2) "**Checkpoint:** `let &Point{x,..} = &p` for a `Copy` field copies it out — true or false? *(False — still binds by ref; verified.)*" Probe: both `let &Point{x,..} = &p; x + 1` and `let Point{x,..} = p; x + 1` compile and print `42` with `x: i32` — for `Copy` fields the binding-mode copy *does* copy out. The "verified" answer is backwards, and the Fix paragraph ("`x: &T` — even for `Copy` fields") repeats the error. The `ref name` Try-it is correct (probe: "cannot explicitly borrow within an implicitly-borrowing pattern").

**§11.2 E0599 — No Method Named**
- **WRONG (central example):** the ERR snippet annotates `r.bytes().count()` as "ERROR E0599: no method `bytes`". Probe without the import: the error is *"the `bytes` method cannot be invoked on a trait object … `Sized` requirement"* with help "perhaps add a `use` for it: `use std::io::Read;`" — no E0599 code at all. Probe with the import added and the *same snippet otherwise unchanged*: compiles, counts 3. So the stated fix ("trait must be in scope") is right but the named error/diagnostic is fabricated, and the SNIP:OK then abandons `bytes().count()` for `read_exact(&mut [0u8;3])` — different semantics (first 3 bytes, not a count) presented as "the fix". The leftover in-text authorial confusion ("needs use std::io::Read in scope? no — bytes() is Read's... see fix") is shipped to students verbatim.

**§11.3 E0106 — Missing Lifetime Specifier**
- SKIM-to-KEEP: textbook elision failure; the one-signature fix is correct. "'a = intersection (shortest wins)" is a serviceable colloquialism. No factual issues found.

**§11.4 E0503 — Used While Mutably Borrowed (and NLL)**
- KEEP in intent (NLL last-use reasoning is the heart of the clinic).
- **WRONG taxonomy:** the heading promises E0503 but the ERR snippet is E0502 (lesson admits this mid-text — then keeps the E0503 heading anyway). The distinguishing claim ("E0503 proper appears when the *owner itself* is used (moved/read as a value) during the `&mut`'s live range") fails all three probes: reading the owner (`println!("{v:?}")`) → **E0502**; moving the owner (`let t = v;`) → **E0505**; assigning the owner (`v = vec![9];`) → **E0506**. No snippet in the lesson produces E0503, yet the §11.10 gate demands students "name the fix pattern for … E0503". In an *error clinic*, teaching three wrong code attributions is the worst-category defect.

**§11.5 E0596 / E0384 / E0594 — Mutability Trio**
- SKIM: `mut` bindings and `&mut self` vs `&self` are CS1-plus-one-idea for this persona; the trio format is fine but three micro-lessons' worth of content is one. Diagnoses themselves are correct (verified shapes are standard). `RefCell` checkpoint answer is correct.

**§11.6 E0505 — Cannot Move Out Because Borrowed**
- Correct (probe of `fixed2` prints `hi`/`hi`), but it is the *third* telling of the same NLL story (§11.1 moves, §11.4 borrows, §11.6 moves again). This persona skims §11.6's Idea paragraph entirely; its only new content is the E0505 label — which §11.4's text needed and didn't have.

**§11.7 E0658 — Unstable Feature**
- MIXED: the stable-spelling lesson is valuable; three of the four examples verify (probe: `AsyncFn<Output = i32>` → E0658 precise-format + E0658 `async_fn_traits` + E0107, three errors not one; parenthesised `AsyncFn() -> i32` compiles; `#[optimize(size)]` → E0658 on 1.100.1; `Iterator::intersperse` → E0658 unstable).
- UNVERIFIABLE-ON-PINNED-TOOLCHAIN: "`#[optimize(…)]` (stable 1.101)" and the checkpoint "stabilised in 1.101" assert a future release's contents with no local evidence possible on 1.100.1. Forward claims in a "verified" unit need a source/date or removal. "deref patterns" is listed with no snippet; the obvious destructure probe compiles fine via match ergonomics, so the example as named will confuse.

**§11.8 E0061 / E0412 / E0432 / E0433 — Arity & Names**
- SKIM: rename/import errors are the shallow end of diagnostics; the bundled four-code format is efficient but content-light.
- IMPRECISE: checkpoint "E0432 vs E0433? *(item-in-import vs whole path/crate missing)*" — E0433 is "failed to resolve" for paths in use positions generally (modules, types, values), not specifically "whole crate". Also the OK fix silently replaces `takes_two` fn with a closure `sum`, churning names for no reason; students copying the pattern learn nothing about E0061's actual fix (add the argument).

**§11.9 E0107 — Wrong Number of Generic Arguments**
- SKIM: one-paragraph concept correctly stated (too-many never infers; turbofish pins). No factual issues. The Try-it ("inference fills `i32` from the literal") is really integer-defaulting, a distinction a theory-strong reader notices being glossed.

**§11.10 Clinic Protocol (Put It Together)**
- KEEP: the 30-second protocol is the unit's actual product. Probe of the `clinic` snippet verified all four output lines exactly, including the overflow message.
- DESIGN GAP: the "real drill" plants E0308, E0382, E0004 — none of which any §11.x lesson taught — and E0599 "missing `Read` import" (see §11.2: that shape doesn't emit E0599). The gate also demands the bogus E0503 pattern from §11.4. Navigation: done-check counselling "→ [Unit 8] for the summit" after Unit 11, while the footer also says Next: Unit 8, strands the linear reader between Units 8 and 12.

### Unit 12 — `rust/lessons/u12-projects-deep.md`

**§12.1 Project: Temperature Converter v2**
- SKIM (math) / KEEP (typed errors): conversion arithmetic is CS1; the `Result`/`Display`/`Error` scaffolding is the point.
- WRONG-by-omission (starter defects, probe-verified): `convert("NaN c")` → `Ok("NaNF")`, `convert("inf c")` → `Ok("infF")` (f64 parse accepts non-finite; no `is_finite` guard), `convert("100 c extra")` → `Ok("212.0F")` (trailing tokens ignored), `convert("100c")` → `Err(BadUnit("missing"))` (unit-presence checked *before* number parse, so the error blames the wrong token). A "tested library fn" starter that accepts NaN degrees teaches the validation habit the unit claims to build. Fix belongs in the starter, not only in student homework.

**§12.2 Project: File Word Counter**
- MIXED: `wc`-lite is CS1-shaped; the `From<io::Error>` + exit-code discipline is the keeper.
- IMPRECISE/DESIGN: counts `text.chars().count()` while the Build says "compare against `wc`/`wc -w` … (empty, unicode, CRLF)" — probe: `"héllo\r\nwörld\n"` → chars=13, bytes=15, so chars ≠ `wc -c` bytes (and `wc -m` is locale-defined); the unicode fixture is guaranteed to "disagree" for reasons the lesson never explains. Three more quiet defects: NotFound is mapped to a *Usage* error (a missing file is not a usage mistake) and the checkpoint enshrines it; extra CLI args are silently ignored; `std::env::args()` panics on non-Unicode paths — contradicting §10.2's own advice two units earlier. `WcErr` implements `Error` without `source()`, dropping the io error chain.

**§12.3 Project: CSV Summariser**
- Repetition flag (with §§12.4–12.5): third `HashMap::entry` counting project in a row; this persona skims the hand-split parser.
- DESIGN: malformed rows are `continue`d silently and `summarize` returns only the map, so the checkpoint demand ("skipped *and counted*") is impossible without a signature redesign the lesson never signals. Ties after `sort_by(count desc)` inherit HashMap iteration order (nondeterministic — see §12.4 probe) and are never flagged here either.

**§12.4 Project: Log Analyser Pipeline**
- KEEP: streaming pipeline shape.
- WRONG-by-omission (probe-verified): with tied counts, output order rotates run-to-run (6 runs of the tie fixture cycled `db/io/net`, `io/net/db`, `net/db/io`, … all `=2`) because `into_iter` over `HashMap` + count-only sort has no tiebreak. The lesson's sample hides it (2 vs 1). Also `reader.lines().map(|l| l.unwrap_or_default())` silently converts I/O errors into empty lines — the opposite of §10.4's `line?` discipline taught two lessons earlier. `strip_prefix("ERROR ")` misses tab/padded levels; module extraction yields `""` for `"ERROR : x"`.

**§12.5 Project: Expense Tracker**
- Repetition flag (see §12.3): same entry-API totals shape, `|` delimiter. Skim after §12.3.
- IMPRECISE: checkpoint says "no float sums anywhere" while the starter prints money as `cents as f64 / 100.0` — the sums are integers but the display path reintroduces float (lossy past 2^53 cents, and `:.2` rounding is doing formatting work integer ops should do). Decimal input (`12.99`) fails parse and is silently skipped, unexplained. Integer-division formatting is a one-liner the lesson should model.

**§12.6 Project: Bank Account (Invariants)**
- KEEP in intent: invariants-as-methods is the best idea in Unit 12.
- **WRONG (probe-verified):** Idea claims "transfer is atomic-or-nothing"; `transfer` does `withdraw` then `to.cents += amt` with unchecked arithmetic. Probe (catch_unwind around the lesson's exact code, target at `i64::MAX`, transfer 1): `caught=true a=9 b=9223372036854775807` — the source *was* debited, destination unchanged, panic in between. In release builds the `+=` wraps silently instead (negative balance, invariant "never negative" broken without any error). `deposit` has the same hole. §10.11 taught `NonZero`/checked wrappers; §12.6 needed `checked_add` (or `NonZeroI64` amounts) and its absence falsifies the headline claim. Minor: `owner` field is never read (dead-code warning on the SNIP:OK).

**§12.7 Project: To-Do Workspace**
- SKIM: a two-crate workspace for `Vec<String>` tasks is ceremony; this persona will skim the layout diagram.
- DESIGN/IMPRECISE: Idea promises "typed errors", code returns `Result<(), String>` and a bare `bool` from `complete_line` that conflates out-of-bounds with already-done (both `false`). The `open|title` line format breaks if a title contains `\n` (trim only ends) — a format-injection bug in the persistence layer the project is ostensibly teaching. The snippet also carries a stray `fn main` inside the "lib.rs shape" block.

**§12.8 Project: Parallel Word Counter**
- KEEP in intent: scoped threads without `Arc` is a genuinely Rust-idiomatic lesson.
- WRONG-by-omission (probe-verified): running the starter prints `words=801`, not the 900 a reader computes (9 words × 100) — `"…dog".repeat(100)` merges `dogthe` at all 99 seams, and `split_inclusive(' ')` chunking preserves the merged tokens. The lesson never states the expected total, so students "fixing" their correct program to match an assumed 900 will chase a ghost. Also: the starter allocates `owned_chunks` by copying the whole text into new Strings before borrowing slices of it — undercutting the zero-copy selling point; Idea says "over file chunks" but code chunks an in-memory string; the Gotcha ("threads for CPU work < file count") compares unlike quantities and teaches nothing.

**§12.9 Project: Async HTTP Client**
- DESIGN MISMATCH: Idea says "**N URLs concurrently**"; the code is a sequential `for url in urls { … .await }` loop. Bounded concurrency/`join_all` is deferred to Build homework, so the starter teaches the serial pattern in a project named for concurrency. Timeout wraps only `send()` — a slow body download after headers would escape it, unmentioned. (FRAG; not compiled here — companion-verification is asserted by the authors.)

**§12.10 Project: TCP Echo Server**
- DESIGN MISMATCH: Idea promises "graceful shutdown on Ctrl+C (signal concept)"; the code is an unconditional accept loop with `?` on `accept()` (one transient accept error kills the server) and no signal handling anywhere. The doc comment ("run until the task is aborted/dropped") contradicts the Idea line. Unbounded `lines()` buffering (no max-line guard) is a slow-loris-shaped hole for a networking lesson. (FRAG; not compiled here.)

**§12.11 Project: Shape Engine (Final Form)**
- MIXED: `total_cmp` sort is correct and keeper-grade.
- WRONG-by-omission (probe-verified): `parse("circle -1")` → `Ok(3.14159…)`, `parse("square -2")` → `Ok(4.0)`, `parse("circle NaN")` → `Ok(NaN)` — negative/non-finite dimensions sail through (same f64 hole as §12.1, now with sorting NaN shapes by `total_cmp`). Idea promises "generic + dyn engines side by side"; the starter shows only the dyn engine. `main() -> Result<(), ParseErr>` prints errors via `Termination` Debug (`Error: Unknown(…)`) instead of the `Display` discipline §12.1 drilled.

**§12.12 Project: Published Micro-Crate**
- KEEP: publish checklist/MSRV/docs.rs is real professional value; this persona does not skim it.
- WRONG-by-omission (probe-verified): `fmt_bytes(1_048_575)` → `"1024.0 KiB"` (rounding boundary not promoted to `1.0 MiB`) and `fmt_bytes(u64::MAX)` → `"16384.0 PiB"` (no `EiB` unit; f64 mantissa printing 16384.0). The loop promotes on `value >= 1024.0` *before* rounding, so the top sliver of every unit displays as `1024.0`. IMPRECISE: checkpoint "README has a doctest that passes" — README fences are not run by `cargo test` unless wired via `#[doc = include_str!(…)]`; as stated it teaches a cargo behaviour that doesn't exist.

**§12.13 Project: FFI Wrapper**
- KEEP in intent: per-`unsafe`-block invariant table is professional practice.
- WRONG (by inspection of the shown C): `checked_abs` wraps C `abs_int` whose body is `x < 0 ? -x : x` — for `x == i32::MIN`, `-x` is signed-overflow UB in C, and the Rust "checked" wrapper checks nothing. The name asserts the guarantee the code doesn't provide. (Edition-2024 `unsafe extern` spelling in the snippet is correct.) Miri checkpoint is honestly scoped to "Rust-side parts", which is the right caveat, but students should be told Miri cannot execute the C half at all.

**§12.14 Project: Web API (One Framework + One DB)**
- **WRONG (probe-verified, crate):** the pinned sketch uses `.route("/users/:id", …)` with `axum = "0.8"`. Probe on axum 0.8.9: constructing that router panics — *"Path segments must not start with `:`… use `{capture}`"* — while `"/users/{id}"` serves `200` with `id=7` for `/users/7`. The course's own companion (`companions/async-web/src/lib.rs:96`) uses `"/users/{id}"`, so the lesson contradicts its verified reference. Students wiring the sketch get a runtime panic on first boot in a lesson whose checkpoint is about SQL injection hygiene.

**§12.15 Project: Wasm Browser Demo**
- SKIM-to-MIXED: `wasm-bindgen`/`trunk` wiring here is a parts list; the boundary semantics (which types copy across, `JsValue` escape hatches) that would interest this persona are absent. The snippet omits the `crate-type = ["cdylib", "rlib"]` Cargo requirement entirely, so a student following it literally cannot build. (FRAG; not compiled here.)

**§12.16 Project: Embedded Blink + Sensor**
- SKIM (involuntary): zero starter code — three shell commands and a hardware gate ("no board, no fake"). For a laptop-only undergrad this heading is a dead end with no simulation/reading fallback. IMPRECISE: "`core`+`alloc` only; heapless collections" elides that using `alloc` on `thumbv7em-none-eabihf` still requires a global allocator/`#[alloc_error_handler]` story, which is precisely why heapless exists.

---

## 2. Checkpoint upgrades

Conventions: one item per lesson heading, cycling **MCQ(4-opt) → Predict → Fix → Write-3**
(Write-3 = a ≤3-line implementation). **B** = core/breadth (must-pass), **A** = advanced/application,
**★** = expert trap (a plausible wrong answer is built in). All Predict items were compiled and run
on rustc 1.100.1 (edition 2024) unless noted; outputs are exact.

### 2.1 Questions

**Q1 — §10.1 `std::collections` [MCQ · B]**
Which statement is correct?
A. `VecDeque::push_front` is worst-case O(1).
B. `BinaryHeap::peek` removes the maximum.
C. `BTreeMap` iterates in sorted key order.
D. `HashMap` preserves insertion order.

**Q2 — §10.2 `std::env` [Predict · B]**
```rust
fn main() {
    match std::env::var("WAVE2_DEFINITELY_MISSING_9f3a") {
        Ok(v) => println!("ok {v}"),
        Err(e) => println!("err kind={:?} {e}", e),
    }
}
```
What is printed?

**Q3 — §10.3 `std::path` [Fix · A★]**
A student writes:
```rust
let mut p = PathBuf::from("reports");
p.push("/abs/path");
assert_eq!(p, PathBuf::from("reports/abs/path")); // fails
```
Fix the append logic so a user-supplied path fragment is always appended *relative* to `p`, even if it begins with `/` (and on Windows, `\`).

**Q4 — §10.4 `std::fs`/`std::io` [Write-3 · A]**
Inside `fn count_lines(path: &str) -> std::io::Result<usize>`, write ≤3 lines that count the lines of a huge file with bounded memory and propagate I/O errors.

**Q5 — §10.5 `std::process` [MCQ · A★]**
A child writes 300 KB to stderr and a line to stdout. The parent calls `Command::output()`. What happens?
A. Deadlock: `output()` only drains stdout reliably.
B. It completes; `output()` collects both stdout and stderr.
C. It panics with a broken-pipe error.
D. Stderr is discarded.

**Q6 — §10.6 `std::time` [Predict · A]**
```rust
use std::time::Duration;
fn main() {
    let d = Duration::from_millis(1500);
    println!("{} {}", d.as_secs(), d.subsec_millis());
    println!("{:?}", Duration::from_secs(u64::MAX).checked_add(Duration::from_secs(1)));
    println!("{:?}", Duration::from_secs(90).checked_mul(2));
}
```
Exact stdout?

**Q7 — §10.7 `std::convert` [Fix · A★]**
```rust
struct Small(u8);
impl From<i32> for Small {
    fn from(v: i32) -> Self { Small(v as u8) }
}
```
This compiles. What is wrong with it as an API, and what is the correct trait shape for `Small::from(300)`?

**Q8 — §10.8 `std::ops` [Write-3 · B]**
For the lesson's `Vec2 { x: i32, y: i32 }` (already `Add`), write ≤3 lines implementing `Neg` so `-v` works.

**Q9 — §10.9 `std::marker`/`PhantomData` [MCQ · A★]**
```rust
struct Iter<'a, T> { slice: &'a [T], _marker: PhantomData<T> }
```
You delete the `_marker` field (and its initializer). What happens?
A. E0392: parameter `T` is never used.
B. It still compiles; `T` is used by `slice`.
C. Runtime cost appears.
D. The type stops being `Send` for `T: Send`.

**Q10 — §10.10 `std::any`/`std::panic` [Predict · A]**
Using the lesson's `guarded` (`catch_unwind`, `UnwindSafe` bound), what does `println!("{:?}", guarded(|| panic!("boom")))` print to **stdout**?

**Q11 — §10.11 `std::num`/`std::cmp` [Fix · B]**
```rust
let nz = NonZeroU8::from(0u8);
println!("{}", nz.get());
```
Fix these two lines so the program prints `none`.

**Q12 — §10.12 `std::ffi` [Write-3 · A]**
Write ≤3 lines for `fn to_cstring(s: &str) -> Result<CString, String>` that succeeds for `"hi"` and errors (never panics) for `"a\0b"`.

**Q13 — §11.1 E0507 [MCQ · A★]**
`p: &Point`, `Point { name: String, x: i32 }`, `x` is `Copy`:
```rust
let &Point { x, .. } = &p;
println!("{}", x + 1);
```
A. Compile error: `x` is `&i32`.
B. Compiles; `x` is the copied `i32`.
C. E0507: cannot move out of borrowed content.
D. Compiles only after adding `ref`.

**Q14 — §11.2 E0599 [Predict · A★]**
```rust
fn count_bytes(r: &mut dyn std::io::Read) -> usize { r.bytes().count() }
fn main() {
    let mut data: &[u8] = b"abc";
    println!("{}", count_bytes(&mut data));
}
```
(No `use std::io::Read;` anywhere.) Does it compile? If not, give the first error. Then: does *only adding* `use std::io::Read;` (changing nothing else) fix it, and what does it print?

**Q15 — §11.3 E0106 [Fix · B]**
Fix the signature so it compiles: `fn pick(x: &str, y: &str) -> &str` (E0106).

**Q16 — §11.4 E0502/E0503/NLL [Write-3 · A]**
Setup: `let mut v = vec![1,2,3]; let m = &mut v;` Write ≤3 statements that push `4` via `m`, print `v` through `m`, and then print `v` itself — with no borrowck error.

**Q17 — §11.5 Mutability trio [MCQ · B]**
`fn bump(&self) { self.n += 1; }` errors E0594. With no interior mutability, the correct receiver is:
A. `&self` (already)
B. `&mut self`
C. `mut self`
D. `self` by value is the only option

**Q18 — §11.6 E0505 [Predict · B]**
```rust
fn fixed2() {
    let s = String::from("hi");
    let r = &s;
    println!("{r}");
    let t = s;
    println!("{t}");
}
```
Exact stdout?

**Q19 — §11.7 E0658 [Fix · A★]**
Fix the bound: `fn future_bound<F: AsyncFn<Output = i32>>(_f: F) {}`. Give the stable spelling and name every error the original produces on 1.100.1.

**Q20 — §11.8 Arity & names [Write-3 · B]**
Write ≤3 lines that import the map type and build a `HashMap<&str, i32>` containing `"x" -> 1`, starting from the broken name `HashMapMissing`.

**Q21 — §11.9 E0107 [MCQ · B]**
`struct Wrap<T>(T);` then `let _w: Wrap<i32, String> = Wrap(1);` fails because:
A. `i32` needs a turbofish here.
B. The definition takes 1 generic parameter; 2 were supplied.
C. `String` is not `Copy`.
D. Generic arguments cannot be named in a type annotation.

**Q22 — §11.10 Clinic protocol [Predict · A]**
Run the lesson's `clinic` loop over `["42", "", "nope", "999999999999999999"]`. Exact stdout (4 lines)?

**Q23 — §12.1 Temperature converter [Fix · A★]**
The starter `convert` accepts `"NaN c"`, `"inf c"`, and `"100 c extra"`, and reports `"100c"` as `BadUnit("missing")`. Rewrite the validation portion so: non-finite numbers are `BadNumber`, extra tokens are rejected, and `"100c"` is not blamed on a missing unit.

**Q24 — §12.2 Word counter [Write-3 · A]**
Given `let text = String::from("héllo\r\nwörld\n");`, write ≤3 lines printing `words chars bytes` in the `wc` sense (bytes = `wc -c`), and state the three numbers.

**Q25 — §12.3 CSV summariser [MCQ · A]**
`summarize` as written handles the malformed rows `"bogus-row"` and `"x,zz"` by:
A. Counting them and returning the count alongside the map.
B. Silently skipping them; the `HashMap`-only return type cannot report them.
C. Panicking on the parse.
D. Treating the header row as data.

**Q26 — §12.4 Log analyser [Predict · A★]**
With the lesson's `top_errors` (count-only sort) over `"INFO boot\nERROR net: timeout\nERROR db: locked\nERROR net: reset"`, exact stdout (2 lines)? And would the answer be stable across runs if `net` and `db` both counted 2?

**Q27 — §12.5 Expense tracker [Fix · B]**
Replace `println!("{cat}: ${:.2}", cents as f64 / 100.0);` with integer-only formatting. Your fix must print `-450` cents as `-$4.50` and `5` as `$0.05`.

**Q28 — §12.6 Bank account [Write-3 · A★]**
Write ≤3 lines for `deposit`'s mutation step that reject `amt <= 0` *and* refuse an overflowing balance without mutating `self.cents` on failure. (You may assume a suitable error variant exists or name one.)

**Q29 — §12.7 To-do workspace [MCQ · A]**
`complete_line(&mut list, idx) -> bool` returns `false` in two different situations:
A. Out-of-bounds index and already-`done` line — indistinguishable to the caller.
B. Out-of-bounds and empty-title.
C. It returns `false` only on parse errors.
D. `bool` here fully encodes the error.

**Q30 — §12.8 Parallel word counter [Predict · A★]**
Run the lesson's scoped-thread starter verbatim (it prints `words={total}`). Exact stdout?

**Q31 — §12.9 Async HTTP client [Fix · A]**
The starter awaits each URL inside a plain `for` loop. Rewrite the fetch loop so the requests run concurrently with a bounded limit of 8, keeping the per-request 5-second timeout and the three-way outcome reporting.

**Q32 — §12.10 TCP echo server [Write-3 · A]**
Rewrite the accept loop's head in ≤3 lines so Ctrl+C breaks the loop gracefully (instead of running until aborted), while accepted connections still spawn their echo tasks.

**Q33 — §12.11 Shape engine [MCQ · A★]**
Under the starter `parse`, `parse("circle -1")` yields:
A. `Err(BadNumber("-1"))`
B. `Ok` circle of radius `-1` (area ≈ 3.14)
C. A panic in `area()`
D. `Err(Unknown("circle"))`

**Q34 — §12.12 Micro-crate [Predict · A★]**
Using the lesson's `fmt_bytes` verbatim, exact outputs for `fmt_bytes(1_048_575)` and `fmt_bytes(u64::MAX)`?

**Q35 — §12.13 FFI wrapper [Fix · A★]**
`checked_abs(x: i32) -> i32` calls C `abs_int` (`x < 0 ? -x : x`). For which input is this UB, and rewrite the wrapper's signature/guard so the Rust side actually checks it.

**Q36 — §12.14 Web API [Write-3 · A★]**
Write ≤3 lines registering `GET /users/<id>` on axum **0.8** with a parameterized sqlx query. (The lesson's sketch will not survive first boot — yours must.)

**Q37 — §12.15 Wasm demo [MCQ · B]**
For `#[wasm_bindgen] pub fn greet(name: &str) -> String`, which statement about the JS boundary is correct?
A. wasm-bindgen copies `&str`/`String` across the boundary; JS never holds a Rust reference.
B. JS receives a live reference to the Rust `String`.
C. Any `String` crossing requires manual `unsafe extern`.
D. The function can only be tested inside a browser.

**Q38 — §12.16 Embedded [Predict · A★]**
For a `#![no_std]` lib crate (edition 2024):
```rust
pub fn make<'a>(s: &'a str) -> String { s.to_string() }
```
Name the first two compiler errors.

### 2.2 Answer key

**Q1 — C.** `B` is wrong (`peek` doesn't remove), `D` wrong (no order guarantee), `A` wrong (growth is amortized O(1), worst-case O(n) copy). BTreeMap's sorted iteration is the guaranteed property.

**Q2 —** `err kind=NotPresent environment variable not found` (probe-verified). `var` returns `Err(NotPresent)`; it never panics on a missing key.

**Q3 —**
```rust
use std::path::{Component, Path, PathBuf};
fn append_relative(base: &mut PathBuf, user: &str) {
    for c in Path::new(user).components() {
        if let Component::Normal(seg) = c { base.push(seg); }
    }
}
```
`push`/`join` with an absolute **or rooted** path replaces the base (probe: `join("/abs")` → `/abs`, `join("\\abs")` → `\abs` on Windows). Re-appending only `Normal` components forces relativity and also drops `..` traversals. ★ The trap: treating this as a Unix-only separator issue.

**Q4 —**
```rust
let reader = BufReader::new(File::open(path)?);
let mut n = 0;
for line in reader.lines() { line?; n += 1; }
```
(then `Ok(n)`). Note: no `trim_end()` needed for CRLF — `lines()` strips `\r\n` (probe, §1/§10.4). `reader.lines().count()` would be wrong: it counts `Err` items as lines instead of propagating them.

**Q5 — B.** Probe: child flooding 300 KB of stderr completed under `output()` (`stderr_len=300000`, exit 0). `output()` drains both pipes concurrently; the deadlock shape is manual piped `spawn` + `wait()` before reading. ★ This corrects the lesson's Gotcha (§1/§10.5).

**Q6 —**
```
1 500
None
Some(180s)
```
Probe-verified. `from_millis(1500)`: 1 s + 500 ms remainder. `checked_add` past `Duration::MAX` is `None` (unconstrained `+` would panic).

**Q7 —** The API is a lie: `From` is a losslessness *contract*; the compiler does not check it (probe compiles, 300→44 silently). Correct shape:
```rust
impl TryFrom<i32> for Small {
    type Error = std::num::TryFromIntError;
    fn try_from(v: i32) -> Result<Self, Self::Error> { Ok(Self(u8::try_from(v)?)) }
}
```
`300` becomes `Err`. ★

**Q8 —**
```rust
impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self { Vec2 { x: -self.x, y: -self.y } }
}
```

**Q9 — B.** Probe: the struct without `_marker` compiles and runs — `&'a [T]` already uses `T`, so no E0392. `PhantomData` matters when the parameter appears *nowhere else* (variance/drop-check honesty). ★ Corrects §10.9's Try-it.

**Q10 —** `Err("caught panic")` on stdout (probe-verified; the panic message itself goes to stderr). `panic=abort` builds would not reach this line at all.

**Q11 —**
```rust
match NonZeroU8::new(0) {
    Some(nz) => println!("{}", nz.get()),
    None => println!("none"),
}
```
`NonZeroU8::from(0u8)` does not exist — probe is E0308 ("expected `NonZero<u8>`"). ★ (Lesson's Try-it claims a panicking `From`; there is none.)

**Q12 —**
```rust
CString::new(s).map_err(|e| format!("interior NUL at byte {}: {}", e.nul_position(), e))
```
One line suffices (`map_err(|e| e.to_string())`). Note the boundary: `CString::new` checks NUL only; non-UTF-8 *bytes* are accepted from `Vec<u8>` and only rejected by `to_str()` (probe, §1/§10.12).

**Q13 — B.** Probe-verified twice (`let &Point{x,..} = &p` and `let Point{x,..} = p` both print `42` from `x+1`): match ergonomics copies `Copy` fields out; only non-`Copy` fields bind by reference. ★ Directly contradicts §11.1's checkpoint answer.

**Q14 —** Does not compile. First error (probe): *"the `bytes` method cannot be invoked on a trait object"* — `Sized` requirement — with help suggesting `use std::io::Read;`. **Not E0599.** Adding only the import fixes the identical body: compiles and prints `3`. ★ The lesson's named code and its replacement fix are both wrong; the real fix is one import line.

**Q15 —** `fn pick<'a>(x: &'a str, y: &'a str) -> &'a str`. One shared lifetime for both inputs and the output.

**Q16 —**
```rust
m.push(4);
println!("{:?}", *m);
drop(m);
```
Read/write through `m` while its borrow lives; `drop(m)` (or simply making the println `m`'s last use) ends the borrow so the following `v` print is legal under NLL. The error avoided is **E0502** (probe-verified for the read-owner-while-live shape), not E0503.

**Q17 — B.** `&mut self` is the receiver that permits field mutation without interior mutability. `mut self` would consume `self` (a different, ownership-changing mistake).

**Q18 —**
```
hi
hi
```
Probe-verified: `r`'s last use precedes the move, so NLL ends the borrow and `let t = s;` is legal.

**Q19 —** Stable spelling: `fn future_bound<F: AsyncFn() -> i32>(_f: F) {}` (probe compiles). The original produces **three** errors on 1.100.1 (probe): E0658 precise-format-of-Fn-traits, E0658 unstable `async_fn_traits`, and E0107 (trait takes 1 generic argument, 0 supplied) — fixing the first error's `help:` (parenthesised notation) clears all three. ★

**Q20 —**
```rust
use std::collections::HashMap;
let mut m: HashMap<&str, i32> = HashMap::new();
m.insert("x", 1);
```

**Q21 — B.** `Wrap` is defined with one parameter; supplying two type arguments is E0107. (Too *few* would infer.)

**Q22 —**
```
"42" -> 42
"" -> Err: empty input
"nope" -> Err: bad number "nope": invalid digit found in string
"999999999999999999" -> Err: bad number "999999999999999999": number too large to fit in target type
```
Probe-verified line-for-line.

**Q23 —**
```rust
let toks: Vec<&str> = input.split_whitespace().collect();
if toks.is_empty() { return Err(TempErr::Empty); }
if toks.len() != 2 { return Err(TempErr::BadUnit(input.trim().into())); }
let n: f64 = toks[0].parse().map_err(|_| TempErr::BadNumber(toks[0].into()))?;
if !n.is_finite() { return Err(TempErr::BadNumber(toks[0].into())); }
```
Probe of the starter: `"NaN c"` → `Ok("NaNF")`, `"inf c"` → `Ok("infF")`, `"100 c extra"` → `Ok("212.0F")`, `"100c"` → `Err(BadUnit("missing"))`. Token-count-first ordering fixes the misattributed error; `is_finite` closes the f64 parse hole (`"1e3 c"` remains legitimately accepted). ★

**Q24 —**
```rust
println!("{} {} {}",
    text.split_whitespace().count(),
    text.chars().count(),   // wc -m (chars)
    text.len());            // wc -c (bytes)
```
Output: `2 13 15` (probe-verified: é/ö are 2-byte chars; `\r` counts as a char/byte).

**Q25 — B.** `summarize` `continue`s past both bad rows and returns only `HashMap<String, i64>` — the skipped count is unrepresentable without changing the signature (the Build checkpoint implicitly requires that redesign; the lesson never says so).

**Q26 —**
```
net: 2
db: 1
```
Probe-verified (distinct counts → fully determined). **No**, it would not be stable with tied counts: probe across 6 runs rotated `db/io/net` orders (all `2`) because HashMap iteration order feeds a count-only sort with no tiebreak. ★

**Q27 —**
```rust
println!("{cat}: {}{}.{:02}",
    if cents < 0 { "-$" } else { "$" },
    cents.unsigned_abs() / 100,
    cents.unsigned_abs() % 100);
```
Probe-verified formatting: `1299 -> $12.99`, `-450 -> -$4.50`, `5 -> $0.05`, `0 -> $0.00`. (Beware `div_euclid`/`rem_euclid` on negatives: `-1299` → `-13` + `1` ⇒ `-13.01` — wrong sign placement.)

**Q28 —**
```rust
if amt <= 0 { return Err(BankErr::BadAmount(amt)); }
self.cents = self.cents.checked_add(amt).ok_or(BankErr::Overflow)?;
Ok(())
```
Probe of the starter's unchecked version: transfer into a maxed account panics *after* debiting (`a=9`, `b=i64::MAX` unchanged) in debug, and wraps to a negative balance in release — "atomic-or-nothing" and "never negative" both fail. `checked_add` on *both* the debit-credit pair (or pre-checking the credit side before `withdraw`) is the invariant-preserving shape. ★

**Q29 — A.** `list.get_mut(idx)` → `None` (out of bounds) and `Some(line)` not starting with `"open|"` (already done) both fall into `_ => false`. The caller cannot distinguish "no such task" from "already completed" — the typed-error promise in the Idea line is not kept by a `bool`.

**Q30 —** `words=801` (probe-verified running the starter verbatim; probe also showed 9 chunks). Why not 900: `"the quick … dog".repeat(100)` concatenates without a trailing space, merging `dog`+`the` into `dogthe` at all 99 seams — 900 − 99 = 801 tokens. ★ The lesson never states the expected total.

**Q31 —**
```rust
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

**Q32 —**
```rust
tokio::select! {
    conn = listener.accept() => { let (sock, _) = conn?; tokio::spawn(echo(sock)); }
    _ = tokio::signal::ctrl_c() => break,
}
```
As an accept-loop head inside `loop { … }`. The lesson's code has no signal handling at all (§1/§12.10); `conn?` here still propagates accept errors — a production loop would log-and-continue, which is a fine discussion point.

**Q33 — B.** Probe of the starter's `parse` verbatim: `"circle -1" -> Ok(3.141592653589793)`, `"square -2" -> Ok(4.0)`, `"circle NaN" -> Ok(NaN)`. Negative and non-finite dimensions are accepted; no `BadNumber` fires because `-1`/`NaN` parse fine as `f64`. ★

**Q34 —**
```
1024.0 KiB
16384.0 PiB
```
Probe-verified (with the `n ->` prefix in the probe). `1_048_575` is 1023.999… KiB: the promotion loop stops below 1024.0, then `{:.1}` rounds the display up to `1024.0` instead of promoting to MiB. `u64::MAX` exhausts the 6-entry unit table at PiB. ★

**Q35 —** `x == i32::MIN`: C's `-x` overflows `int` (UB), so the "checked" name is false advertising. Honest wrapper:
```rust
pub fn checked_abs(x: i32) -> Option<i32> {
    let v = x.checked_abs()?;
    // SAFETY: v >= 0 fits i32; abs_int is pure and total on non-negative inputs.
    Some(unsafe { abs_int(v) })
}
```
(Or simply return `x.checked_abs()` and delete the FFI — a legitimate answer if the point is the guard.)

**Q36 —**
```rust
.route("/users/{id}", get(|Path(id): Path<i64>, State(pool): State<Pool>| async move {
    sqlx::query("SELECT id, name FROM users WHERE id = ?").bind(id).fetch_optional(&pool).await
}))
```
Probe on axum 0.8.9: `"/users/:id"` **panics at router construction** ("Path segments must not start with `:`… use `{capture}`"); `"/users/{id}"` answers `200` with `id=7` for `/users/7`. The `?` bind (vs formatting SQL) is what the checkpoint greps for. ★

**Q37 — A.** wasm-bindgen marshals `&str`/`String` by copying across the boundary (allocating on the other side); JS never retains a Rust reference, and simple conversions need no `unsafe`. Pure logic like `greet` is also callable from native `cargo test`.

**Q38 —** Probe-verified (`--crate-type lib`, edition 2024): **E0425** "cannot find type `String` in this scope" and **E0599** "no method named `to_string` found for reference `&'a str`". Fix: `alloc::string::String` + `alloc::borrow::ToOwned` (with `extern crate alloc;`) — `core`'s prelude has neither. ★

---

## 3. Advanced bridges (per unit)

### Unit 10
1. **Ordered-map operations:** `BTreeMap::range` bounds, `split_off`, and building a total-order newtype around `f64` via `total_cmp` — range-query/second-order-statistics thinking this persona knows from CS2 and will demand. *Belongs in §10.1/§10.11; source: Rust std docs, `alloc::collections::BTreeMap` (`range`, `split_off`) and `f64::total_cmp`.*
2. **Hashing as a security/robustness surface:** SipHash-1-3 DoS resistance, per-process random keys ⇒ nondeterministic iteration (the §12.4 tie bug's root cause), and custom `BuildHasher`s for deterministic or faster maps. *Belongs in §10.1 (and pays off in §§12.3–12.4); source: std docs, `std::collections::HashMap` ("not guaranteed to be deterministic"), `hash_map::RandomState`.*
3. **Path normalization & symlinks:** `components()` does not resolve `..` (probe-verified `a/b/../c != a/c`); `fs::canonicalize` resolves `.`/`..`/symlinks at I/O cost and with Windows verbatim-prefix (`\\?\`) consequences. *Belongs in §10.3; source: std docs, `std::path::Path::components`, `std::fs::canonicalize`.*

### Unit 11
1. **Reading diagnostics like a tool:** spans, `help:`/`note:` structure, `rustc --explain E0xxx`, and `--message-format=json` for editor/CI consumption — the machine-readable companion to the 30-second protocol. *Belongs in §11.10; source: rustc Dev Guide, "Diagnostics"; `rustc --explain` error index.*
2. **Borrow-checker limits:** two-phase borrows, NLL's remaining false positives, closure capture precision (edition 2021 disjoint captures), and Polonius's problem cases — the "why does this *legal-feeling* code still fail" layer interviewers probe. *Belongs in §11.4/§11.6; source: RFC 2094 (Non-Lexical Lifetimes) and the Rust Reference's borrowing rules.*
3. **The missing high-frequency codes:** E0308 (type mismatch), E0382 (use of moved value), E0004 (non-exhaustive patterns), E0277 (trait bound unsatisfied) — all four are *planted* in §11.10's drill but never taught. *Belongs as new §§11.8b–11.9b or in the drill's prerequisite list; source: `rustc --explain E0308` / E0382 / E0004 / E0277.*

### Unit 12
1. **Property-based testing & fuzzing for parsers:** `proptest` strategies that would have caught NaN acceptance (§12.1), negative radii (§12.11), and the `fmt_bytes` rounding sliver (§12.12) automatically; `cargo-fuzz`/libFuzzer for the CSV/log parsers. *Belongs across §§12.1/12.3/12.11; source: The Rust Fuzz Book, "Introduction"; proptest crate docs.*
2. **Concurrency correctness beyond "it ran":** `mpsc` disconnect semantics, scope join/drop order (§12.8's redundant `drop(tx)`), and deterministic interleaving exploration with loom for shared-state code. *Belongs in §§12.8/12.10; source: std docs, `std::sync::mpsc`; loom crate documentation (model-checking for concurrent code).*
3. **Production service operation:** structured `tracing` spans, timeouts that cover response *bodies* (§12.9's `send()`-only gap), retry/backoff with idempotency, DB transactions as the real atomicity mechanism (§12.14), and `tokio::signal` graceful shutdown (promised, absent in §12.10). *Belongs in §§12.9/12.10/12.14; source: tokio docs, `tokio::signal`; sqlx docs, `sqlx::Transaction`.*

---

## 4. Top-10 fix list (factual first, then engagement)

1. `u11-error-clinic.md §11.1` — "False" checkpoint is backwards: `let &Point{x,..}=&p`/`let Point{x,..}=p` copy `x:i32` out (verified prints 42); also Fix text names nonexistent field `y`.
2. `u11-error-clinic.md §11.2` — ERR snippet does not produce E0599 on 1.100.1 (Sized/trait-object error; adding `use std::io::Read;` makes the same code compile), and the OK fix silently swaps `bytes().count()` for `read_exact` of 3 bytes.
3. `u11-error-clinic.md §11.4` — E0503 taxonomy is unsupported by probes: read owner=E0502, move owner=E0505, assign owner=E0506; no snippet in the lesson yields E0503.
4. `u10-stdlib-tour.md §10.4` — `BufReader::lines()` does NOT keep `\r` on CRLF (verified `["a", "b", "c"]`); same stripping applies to `str::lines()`.
5. `u10-stdlib-tour.md §10.5` — `Command::output()` does not deadlock on a 300 KB stderr flood (verified status=0, stderr_len=300000); the deadlock shape is manual piped `spawn`+`wait` before draining.
6. `u12-projects-deep.md §12.14` — axum 0.8.9 route `"/users/:id"` panics at router construction ("Path segments must not start with `:`"); `"/users/{id}"` returns 200 (verified).
7. `u12-projects-deep.md §12.6` — "atomic-or-nothing" transfer is broken by overflow: verified debit leaves a=9, b=i64::MAX after panic; release builds wrap silently.
8. `u10-stdlib-tour.md §10.9` — Try-it premise false: dropping `_marker` from the shown `Iter` still compiles (verified) because `&'a [T]` already uses `T`; no E0392 occurs.
9. `u10-stdlib-tour.md §10.11` — `NonZeroU8::from(u8)` does not exist on 1.100.1 (E0308, expected `NonZero<u8>`); it does not "panic on 0".
10. `u12-projects-deep.md §§12.3–12.5, 12.8–12.10` — engagement/design mismatch bundle: three near-identical HashMap-entry counters, HashMap tie-order nondeterminism never flagged, a sequential loop sold as "concurrently" (12.9), and no Ctrl+C shutdown in 12.10 despite the Idea line.
