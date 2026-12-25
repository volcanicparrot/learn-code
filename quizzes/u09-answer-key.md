# Unit 9 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 9.1)

MCQ B.** ★ `checked_div(0)` → `None` (`u91_modes`). Runtime-operand `MIN/-1` and `MIN%-1` panic in `-O` too, catchable (`x_mindiv_runtime_release`, `x_minmod_runtime_release`). The *literal* `i32::MIN / -1` is compile-denied by `#[deny(unconditional_panic)]` (`x_mindiv_literal_compile`) — the lesson key's "still panics… in release too" is false for the code as written. Literal `255u8+1u8` denied `arithmetic_overflow` (`u91_literal_overflow`).

## Q2 (lesson 9.2)

Predict.** (a) debug: rc 101 "attempt to shift left with overflow"; (b) `-O`: `shift8=1`; (c) `wrapping_shl` = `1` (`x_shift_runtime_debug/release`). ★ With a literal `8` both profiles compile-deny (`u92_shiftmask_release_redo`).

## Q3 (lesson 9.3)

Fix.** Chain: error "comparison operators cannot be chained" (`u93_chain`) → `1 < 2 && 2 < 3`. Float `Eq` derive: E0277 "`f64: Eq` is not satisfied" → use `PartialOrd`, `partial_cmp` = `None` for NaN (`z_cp_93_float_eqderive`, `w93_fix_chain_float` prints `true / None`).

## Q4 (lesson 9.4)

Write-3.**```text
arr[idx()] += rhs();  // prints: rhs idx
````u94_rhs_order` prints `rhs idx  val=5` — RHS first, `idx()` exactly once.

## Q5 (lesson 9.5)

MCQ B.** ★ Per-type probes: Range/RangeInclusive/RangeFrom iterate rc 0; RangeTo E0277, RangeToInclusive E0277, RangeFull E0277 (`y95_iter_*`). Option C is the lesson's printed claim — compiled false. (And §9.5's own inventory *does* contain `RangeToInclusive`; SYNTAX §6's table is the one missing it.)

## Q6 (lesson 9.6)

Predict.** ★ E0283 "type annotations needed … type must be known at this point" for the `Debug`-print form (`y96_collect_debuguse`) and unused form (`y96_collect_unused`). E0282 occurs only with a `.len()`-style use (`y96_collect_lenuse`). Fixes both compile: annotation or `.collect::<Vec<_>>()` → `[1, 2] [1, 2]` (`u96_collect_fixed`).

## Q7 (lesson 9.7)

Fix.** `as` results: NaN→0, −3.0→0, 300.0→255, −0.5→0 (`u97_casts`). ★ Lesson sketch compiled: `-0.5 -> Ok(0)` (`z97_fixsketch`) — silent truncation through `as i32`. Correct: reject non-finite or out-of-float-range first, then cast (`w97_corrected`: all four → `Err`, `254.9→Ok(254)`).

## Q8 (lesson 9.8)

Write-3.** `w98_write3_both` prints `drop A / hereA / hereB / drop B` — `_` drops immediately, `_g` at scope end.

## Q9 (lesson 9.9)

MCQ.** (a) A (`1`/`4` — `y99_slice_fixed` family). (b) B — yes, matches with empty rest (prints `7,8`; `_` arm then unreachable-warn).

## Q10 (lesson 9.10)

Predict.** `pos other big` (`z_cp_910_guard_fallthrough` for 5/−1/11): 5 fails the `x>10` guard and falls through; −1 fails both guards (`x>0` false) and reaches `_`.

## Q11 (lesson 9.11)

Fix.** Error: "`box` patterns have been removed (feature `box_patterns`)" (`u911_boxpat`). Rewrite `match &*b { 42 => … }` prints `the answer` then `unbox` prints `7` (`u911_unbox`). `Box::into_inner` would be E0658 (`u911_boxinto`) — do not "fix" it that way (SYNTAX §5 suggests it; see S5a).

## Q12 (lesson 9.12)

Write-3.** `w912_write3` prints `4 42 true 3`. Both fields `Copy`, so `..base` copies and `base.retries` remains usable; with a `String` field the same shape is E0382 partial-move (`u912_partialmove`).

---

