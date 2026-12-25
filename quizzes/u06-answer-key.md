# Unit 6 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 6.1)

MCQ A.** `T: 'a` = no contained reference dies before `'a` (probe `u61_holder`).

## Q2 (lesson 6.2)

Predict `hi`.** `w62_predict_firstword` prints `hi`. Dropping `for<'a>` changes the contract to the elided/late-bound sugar form; this call site still compiles either way (`z62_generic_plain_two_calls` vs `z62_hrtb_two_calls`, both `x|y`) — the lesson never exhibits a call that the plain form rejects, which is the trap.

## Q3 (lesson 6.3)

Fix.** Error first line: "missing required bound on `Item`". Fix: `type Item<'a> where Self: 'a;` (`u63_gat_nowhere_traitonly` → `u63_gat` compiles, prints `a bb ccc`).

## Q4 (lesson 6.4)

Write-3.** `w64_write3` prints `go HI!` (sealed `Tok`, `Shout for str`, `main` prints both). ★ `main` is *inside* the crate, so the sealed impl is legal there; "try impl in main" (§6.4 Do-it-now) fails only for a *downstream* crate — NOT COMPILED downstream.

## Q5 (lesson 6.5)

MCQ B.** HashMap `Debug` order varied across all 6 runs of `z65_hashmap_once`.

## Q6 (lesson 6.6)

Predict `P { x: 1, y: 2 }`.** `w66_derive_predict`. The struct definition and the `println!` stay yours; only the `Debug` impl is generated.

## Q7 (lesson 6.7)

Fix.** E0658 "cannot call conditionally-const method `Vec::<i32>::push` in constant functions" (`u67_const_push_runtime`). Fix: drop `const` (`w67_fix_vec_runtime` prints `[3]`); `Vec::new()` alone is const (`u67_vecnew_constitem` prints `0`).

## Q8 (lesson 6.8)

Write-3.** (a) `debug` (`z_cp_68_cfg_attr_fn`), (b) `release` with `-O` (`z_cp_68_cfg_attr_fn_O`). Feature half: metaprobe undeclared feature rc 101.

## Q9 (lesson 6.9)

MCQ B.** E0038 probe `u69_afit_dyn`.

## Q10 (lesson 6.10)

Predict.** Poll 1 `Pending`, poll 2 `Ready(42)` (`u610_poll`).

## Q11 (lesson 6.11)

Fix.** (1) `std::stream` does not exist: E0433 "cannot find `stream` in `std`" (`zz_std_stream_path`). (2) `&dyn` it anyway: trait-object streams must be boxed. Corrected (futures): `BoxStream` sum prints `18` (asyncprobe `BOXSTREAM`); std-only equivalent polls `Ready(18)` (`w611_fix_stdonly`). Lesson's `stream_sum(&[5,6,7]) == 18` verified in asyncprobe.

## Q12 (lesson 6.12)

Write-3.** (1) dereference raw pointer — `u612_raw`; (2) call unsafe fn/method — `env_setvar2024_unsafe`; (3) access/modify `static mut` — `u615_staticmut_bump`; (4) implement unsafe trait — `z_unsafetrait_safeimpl` E0200 vs correct impl runs; (5) access union field — `z_union_outside` E0133 vs inside runs.

## Q13 (lesson 6.13)

MCQ B.** `u613_cast` prints `43` on this LE host.

## Q14 (lesson 6.14)

Predict.** Line 1 `42`; line 2 `4 8` (`u614_maybeuninit_sizes`). ★ Second part: `Option<String>` = 24 = `MaybeUninit<String>` (niche, no tag) — `z614_sizes2`. The naive "Option always has a tag byte" answer is wrong.

## Q15 (lesson 6.15)

Fix.** Lint `static_mut_refs`: "creating a shared reference to mutable static" even inside `unsafe` (`u615_staticmut_ref2024`; 2021 warns only). Rewrite with `&raw mut COUNTER` + `UnsafeCell` prints `1 2` (`u615_staticmut_bump`).

## Q16 (lesson 6.16)

Write-3.** `render_all_g` in `u616_render` prints `["x", "y"]`. Forced change: slice element type `&dyn Render` → `T` (callers pass `&[Label]` not `&[&dyn Render]`). `dyn` accepts mixed `&[&A, &B]` → `["A", "B"]`; generic mixed slice E0308 (`z_cp_616_*`).

