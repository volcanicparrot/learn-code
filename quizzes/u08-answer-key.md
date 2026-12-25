# Unit 8 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 8.1)

MCQ D.** (A) 2024 emits `warning[E0133]` (`y612_unsafeop2024`); (B) `static_mut_refs` error even in `unsafe`; (C) `asm!` outside `unsafe` E0133 (`u81_asm_outside`), inside prints `asm ok`.

## Q2 (lesson 8.2)

Predict.** `CString::new` returns `Err(NulError)` — "nul byte found in provided data at position: 1" (`y82_cstring`); the FFI call is never reached. (needs `use std::ffi::CString;` — forgetting it is E0433, probed during audit.)

## Q3 (lesson 8.3)

Fix.** Emitting any `rerun-if-changed` switches cargo off its any-file default (buildprobe2 stamp-changed proof). Corrected directives: list BOTH `src/c/helper.c` and `src/c/helper.h`. Old binary prints `5` (stale, stamp unchanged after `.c`-only edit); fixed prints `1005`.

## Q4 (lesson 8.4)

Write-3.** `rustup toolchain install nightly` / `rustup component add miri rust-src --toolchain nightly` / `cargo +nightly miri setup` then `cargo +nightly miri test`. ★ NOT COMPILED on this host (no nightly; component sync rolled back) — and §8.4's printed answer buries these lines inside a broken fence with unrelated "Do it now" text.

## Q5 (lesson 8.5)

MCQ C.** ★ This is the audit's correction to the lesson's keyed answer B. Type-level fact B-side is true (`Box<dyn Error>` is neither Send nor Sync — E0277 probes), but `tokio::spawn` rejects via `F::Output: Send + 'static` (E0277 at tokio 1.55 `spawn.rs:177`, asyncprobe); the future itself satisfies `Send` (`y85_noawait_err_send`, `y85_await_then_err_send` compile). With `+ Send + Sync` the spawn runs and returns the Err (asyncprobe corrected run).

## Q6 (lesson 8.6)

Predict.** E0425 "cannot find value `secret` in this scope" (`u86_hygiene_fail`).

## Q7 (lesson 8.7)

Fix.** `let d: &dyn Source<Item = u32> = &mut counter;` — pinned form compiles and prints `1 2 3` (`u87_source_dynpinned`); unpinned dies E0191 "value of the associated type `Item`… must be specified" (`u87_source_dynmissing`).

## Q8 (lesson 8.8)

Write-3.**```text
let mut g = pair.0.lock().unwrap();
while !ready(&g) { g = pair.1.wait(g).unwrap(); }
```Full mini-program prints `consumer woke / done` (`w88_condvar_mini`). `if` is wrong because `wait` may return without the predicate becoming true (spurious wakeup) — event NOT COMPILED, pattern is the documented guard.

## Q9 (lesson 8.9)

MCQ D only.** A: `syn_mutexguard_redo` + tokio spawn check rc 101. B: `syn_refcell_redo` fails. C: ★ copied-out-but-binding-live still fails (`z_cp_89_owned_before_await`) — even `drop(rc)` fails (`w_rc_drop_send`); only scope-ending the Rc works (`w_rc_scoped_send`). D-scope form compiles; tokio guard across await also compiled separately (`tokio_guard=1`).

## Q10 (lesson 8.10)

Predict.** (a) debug: panic rc 101 "attempt to add with overflow" (`u810_overflow_debug`); (b) `-O`: prints `-9223372036854775808` (`u810_overflow_release`).

## Q11 (lesson 8.11)

Fix.** (a) `next(i32::MAX)`: debug panic "attempt to add with overflow", release wraps to `-2147483648` (`u811_next_max_*`). (b) PowerShell: `$env:RUSTDOCFLAGS="-D warnings"; cargo doc --no-deps` (broken link → rc 101, docprobe) vs `cargo test --doc` (broken doctest assert → rc 101; passing doctest rc 0). ★ The lesson's `RUSTDOCFLAGS="…" cargo doc` line executes in pwsh as `CommandNotFoundException` (probed verbatim).

## Q12 (lesson 8.12)

Write-3.** The lesson's block verbatim; metaprobe `cargo metadata` rc 0 and `cargo package --list` rc 0. (Probe manifest omitted `documentation`/`homepage` and drew that warning — the lesson block itself omits `documentation`, expect the same warning class.)

## Q13 (lesson 8.13)

MCQ B.** ★ NOT COMPILED here: `cargo-expand` not installed, no nightly toolchain (`cargo expand` → "no such command"). Answer reflects the tool's documented nightly-`-Zunpretty` requirement; flagged unverified-by-execution.

## Q14 (lesson 8.14)

Predict.** `cd repo` in a dir with only `fork\`: PowerShell `Cannot find path …\repo because it does not exist` (`PathNotFound`, reproduced by execution). ★ Trap: §8.14's printed block is `gh repo fork <owner>/<repo> --clone; cd <repo>` (matching placeholders — the `cd` targets the clone dir), while the quick-check quotes a *different* command (`gh repo clone owner/repo fork; cd repo`). The `gh` clone-landing half is NOT COMPILED (`gh` absent on this host).

## Q15 (lesson 8.15)

Fix.** Only `#![no_std]` controls std linkage. `#[panic_handler]` is required for a `no_std` binary/app target (not libraries: nostdprobe lib rc 0 without one; std binaries never need a hand-written one). A critical-section impl is required only when the chosen HAL/atomic story needs one. The lesson key's causal claim ("without them the crate links std") is wrong for items 2–3.

## Q16 (lesson 8.16)

Write-3.** `w816_gate_fn` prints `Ok(()) Err("gate red")` for `(true,true)` / `(true,false)` and asserts on `(false, true)`.

