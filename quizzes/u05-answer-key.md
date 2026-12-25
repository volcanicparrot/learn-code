# Unit 5 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 5.1)

B (`5050`).** Sum 1..=100 = 5050 (the classic Gauss classroom sum — a
    nice accountant-friendly anchor: pair 1+100, 2+99, …).

## Q2 (lesson 5.2)

B.** The scope is a room everyone must exit (join) before the borrowed
    data can be shredded — that's why plain borrows are safe inside it (J33).

## Q3 (lesson 5.3)

B-fix:** `let shared = std::sync::Arc::new(vec![1, 2, 3]);` — `Rc`'s
    tally is a plain counter (`!Send`); `Arc`'s is atomic (J23/J34).

## Q4 (lesson 5.4)

C (`[1, 2, 3, 4, 5, 6]`).** Arrival order between two producers is a race,
    but the lesson sorts before printing — deterministic after the sort. (The
    `for_each`/iterator ends only when the *last* `Sender` drops, 5.4 checkpoint.)

## Q5 (lesson 5.5)

B (`count = 4`).** The mutex is the bathroom lock (J36): increments
    serialise, none lost. Without it you'd have the lost-update race.

## Q6 (lesson 5.6)

B.** Poison means "writer fainted mid-entry": audit first, recover via
    `into_inner()` only if the data is still consistent (J36/J37).

## Q7 (lesson 5.7)

D (`SeqCst`).** Strongest ordering, the lesson's "start here" default
    (J38). Weaker orderings only "optimise consciously."

## Q8 (lesson 5.8)

C (only `created, not run`).** Un-awaited/un-polled futures never execute
    their body — clippy's `unused_future` warns about exactly this (5.8).

## Q9 (lesson 5.9)

B.** Std has futures but no executor/`block_on` in the std API the lesson
    targets; you bring Tokio (J40). (Version-claim caveat: §4.)

## Q10 (lesson 5.10)

A (`(1, 2)`, `"timed out"`).** `join!` = both deliveries; `select!` = first
    finisher wins (1 ms beats 60 s) and the loser is dropped (J41).

## Q11 (lesson 5.11)

A:**
    ```text
    async fn fixed(m: &Mutex<i32>) {
        let value = { *m.lock().expect("poisoned") }; // guard drops at }
        other(value).await;                            // await with no lock held
    }
    ```
    Copy out, drop the key, *then* wait (J42). (`other` here stands for the
    lesson's generic awaited work.)

## Q12 (lesson 5.12)

B.** Captured = hidden in the bin (J43); `-- --nocapture` shows it.

## Q13 (lesson 5.13)

C.** Doc examples are executed by `cargo test` — "documentation you can't
    let rot" (5.13). `cargo build` alone would pass happily.

## Q14 (lesson 5.14)

C.** `dbg!` prints to stderr *and* returns the value unchanged — the
    swiss-army "inspect this" macro (5.14).

## Q15 (lesson 5.15)

B.** `-D warnings` promotes every clippy lint to a build failure in CI
    (J45).

## Q16 (lesson 5.16)

B.** Semver requirement `"1"` = `>=1.0.0, <2.0.0` (J46). (Remember: for
    0.x crates the major-version rules differ — worth one clause in 5.16.)

## Q17 (lesson 5.17)

B:**
    ```

**Do it now (60 seconds, before scrolling):** `cargo tree -d` (duplicates) on a project with two versions of one crate.
powershell
    cargo tree
    cargo update
    cargo build --locked
    ```
    (5.17: tree = who-depends-on-what; update stays within semver; `--locked`
    builds only from the committed lockfile.)

## Q18 (lesson 5.18)

B.** `package` = rehearsal/packing preview; `publish` = posting it (J48).

## Q19 (lesson 5.19)

B.** One lockfile + shared build cache; one bad update can affect all
    members (5.19 gotcha) — hence per-crate `cargo update -p`.

## Q20 (lesson 5.20)

A:**
    ```text
    let path = std::env::args().nth(1)
        .ok_or_else(|| CliErr::Usage("usage: wordcount <file>".to_string()))?;
    ```
    (Two lines; a third blank/`let` line is within tolerance. Matches the
    skeleton's `args[1] or Err(Usage)` TODO without panicking on missing args.)

**Unit 6**

