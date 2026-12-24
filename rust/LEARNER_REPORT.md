# Learner Report — Cold Walkthrough (Phases 0–5)

Independent subagent role-playing a true beginner (no prior coding),
working **only** from this folder + the installed toolchain
(`rustc 1.100.1`, host `x86_64-pc-windows-gnu`). All builds typed by hand
under `%TEMP%\opencode\learner\`. This report is the evidence record;
every fix it produced is marked in the files.

**Confidence:** 6/10 with the Rust Book alongside · 4/10 with this folder alone (pre-fix).
**Verdicts:** Phase 0 YES (barely) · Phase 1 NO · Phase 2 YES (3 guesses) ·
Phase 3 PARTIAL · Phase 4 YES · Phase 5 YES (caveat).

## Blockers found (all fixed)

1. **`cargo add rand` on `-gnu` host** → `error calling dlltool 'dlltool.exe':
   program not found` (mingw binutils missing from `PATH`). Docs implied
   `-gnu` was a free pass. → STACKOVERFLOW.md Windows triage rows.
2. **rand 0.10 API** — `random_range` lives on trait `RngExt`, not `Rng`
   (0.8→0.9→0.10 drift). Docs had zero hits for `random_range`/`RngExt`.
   → SYNTAX §1 rand block + pinned `cargo add rand@0.10` in Phase 1.
3. **Phase 3 gate required `impl Drop`** — zero examples in docs, and
   structs/`impl` are Phase 5. → SYNTAX §7 `Guard` preview + gate note.
4. **Phase 11 reqwest wiring** — `cargo add reqwest --features rustls-tls`
   fails on 0.13.5 ("unrecognized feature"); rustls needs `gcc.exe` at
   build time (cc-rs), previously warned only in Phase 15. → pinned
   `reqwest@0.12` + C-compiler prerequisite moved to Phase 11.
5. **stdin idiom** — `String::new()`, `&mut`, `.expect()` on `read_line`
   never shown. → SYNTAX §8 stdin block + Phase 0 full program.
6. **Test skeleton** — `#[cfg(test)] mod tests { use super::*; … }` never
   shown as a block. → SYNTAX §15 + Phase 2 build.

## Confusing (all fixed)

- `ErrorKind::NotFound` + `e.kind()` — named once, never shown. → SYNTAX §11 match-first pattern + STD_REFERENCE row.
- `Display` impl template (`fn fmt`) — needed for Phase 5's custom error enum to print with `{}`. → SYNTAX §9 Display block.
- `Ordering`/`.cmp()` — guessing game impossible from docs alone. → SYNTAX §1 block.
- Phase 2 "arrays only" vs reference examples using `Vec`/`collect` — reconciled via an "enough iterator to survive Phase 2" box in Phase 1 + Phase 4b collections placement.
- `drop(x)` missing from STD_REFERENCE `std::mem` row. → added.
- Phase 0 git commands were prose-only. → exact command sequence in Phase 0 Build (incl. `git config` fallback; note `cargo new` already runs `git init`).

## Verified accurate (learner confirmed, keep)

- E0308/E0382/E0596/E0502 messages match rustc 1.100.1 word-for-word; STACKOVERFLOW fix orders work.
- SYNTAX §7b lifetimes (`longest`, elision, `'static` honesty) carried the Phase 4 gate unaided.
- SYNTAX §4/§5 enum/match examples transferred verbatim to a working shape library.
- Drop-order box (§7) predicted runtime output exactly (`drop Outer` → fields).
- `cargo new` → `edition = "2024"`; overflow debug-panic/release-wrap; first-error-block reading rule.

## Momentum note

Died at: first `cargo build` after `cargo add rand` (dlltool), the rand
call (no API), the Phase 3 gate (no `impl Drop`). All three are now
bridged in the docs. Phase 1 density (0.5 + scalars + control flow +
overflow + casting in one phase) remains heavy — deliberate for a
gate-kept phase; split 0.5 into two sittings if needed.

---

# Third review — facts pass (prelude, versions, semantics)

An independent reviewer (APPROVE WITH FIXES) probed the docs against
`rustc 1.100.1`. Verified-and-fixed: prelude list (`Debug` out;
`Eq`/`Ord`/`PartialEq`/`PartialOrd`, `None`, `thread_local!`,
`debug_assert!` in), AsyncFn parenthesized form (`AsyncFn() -> T`
compiles; `AsyncFn<Output = T>` is `E0658`), harness-wrapper wording
(`SNIP:OK` compiles wrapped, not always standalone), never-type
fallback is *breaking* (`()`→`!`), E0507 Copy-fields row corrected,
1.88 noted for let-chains (edition floor stays 1.85), no-unwrap policy
annotated at its two legal `main`-only sites, AFIT/`FutureExt`,
`static_mut_refs` lint named, `isqrt` 1.84, tool-config
(`rustfmt.toml`/`[lints]`), `cargo login`/`cargo package`, answer keys
for verbal gates. Rejected by probe: `box` is **still** a reserved
keyword (`let box = 5;` errors — reviewer claim wrong); "specialisation"
capstone title means skill specialisation, not the unstable
`specialization` feature (E0554 confirmed unstable).

# Second learner pass — independent corroboration (Phases 0–5)

A second cold-beginner walkthrough (same strict rules; deeper log)
independently hit the **same** blockers — dlltool on the `-gnu` host,
rand API with zero call-site code, manual `Display` body never shown —
and added three new ones, all fixed:

- **EOF spin:** `read_line` returns `Ok(0)` at EOF; a guessing-game loop
  that ignores the byte count produced 474 MB of output before being
  killed. → EOF blocks in SYNTAX §8 (break on `Ok(0)`), ROADMAP Phase 2,
  STACKOVERFLOW panics list.
- **Compile-time overflow deny:** `255u8 + 1u8` is rejected at compile
  time (`arithmetic_overflow`), making the Phase 1 gate's literal demo
  unwritable. → SYNTAX §1 warning + gate rewritten to require a fn
  boundary / parsed input.
- **`[String; N]` trap:** `[String::new(); 3]` needs `Copy` (E0277);
  fix is `[const { String::new() }; N]`. → SYNTAX §8 subsection +
  Phase 2 Build recipe. (Also: E0571 added to ERROR_INDEX top-40,
  `splitn` to §21, `BufReader::lines` worked example in §10, PowerShell
  host notes in Phase 0, README now states SYNTAX is phase-unfiltered,
  Phase 4b is a real scheduled half-phase — no phantom references.)

**Second-pass confidence:** 7/10 (docs + Book), Phases 0/3/4/5 YES,
Phases 1–2 YES with the fixes above applied. The doc→error→help→fix
loop held every time an error was hit.
