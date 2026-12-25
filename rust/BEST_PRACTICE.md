# The Best Way to Do X — Anti-Slop Standard

Most beginners (and most AI-generated code) produce *slop*: it compiles,
it sort of works, and it's wrong in ways that compound. This file is the
course-wide definition of **the right way** for each recurring task.
Every lesson's **Do it now** follows the row for its topic. If your code
doesn't match the Best Way column, redo it — don't move on.

Rule of thumb: **the best way is the smallest correct, idiomatic,
tested thing.** Not the cleverest. Not the shortest that compiles.

## How to use this file

1. Before each **Do it now**, find your topic's row.
2. Write it the Best Way, not your first instinct.
3. After the exercise crate, run the self-check at the bottom.

## The table

| Task | ❌ Slop (predecessors do this) | ✅ Best way (do this) |
|---|---|---|
| Read user input | `unwrap()` the read; panic on EOF | `match read_line` with `Ok(0)` break; trim, then parse (1.13–1.15) |
| Parse numbers | `parse().unwrap()`; crash on `"abc"` | `trim().parse()` → `match`/`ok()?`; validate range (1.15, 7.11) |
| Handle maybe-values | `unwrap()` everywhere | `match` / `if let` / `map`+`unwrap_or(default)`; `unwrap` only in `main`/tests (2.18) |
| Propagate errors | `.unwrap()` / `panic!` in library code | `?` with a typed error + `From`; `source()` chain intact (2.20, 8.5) |
| Own vs borrow | clone everything to silence the checker | borrow `&`/`&mut` first; clone only when two owners must live (3.4–3.12) |
| Fix E0502 | sprinkle `.clone()` | end the borrow scope, copy the *number* out, or return the index (3.10) |
| Collect/count in maps | `contains_key` then insert (two lookups, race window) | one `entry().or_insert(0)` lookup (2.16) |
| Accept text/collections | `fn f(s: &String)`, `fn f(v: &Vec<T>)` | accept the view: `&str`, `&[T]` — most general caller wins (3.8) |
| Iterate & mutate | index loop `for i in 0..v.len()` + `v[i]` | `iter_mut()` / zipped slices; autovec-friendly (3.11, 9.x) |
| Error types in libs | `Box<dyn Error>` everywhere; `anyhow` in public API | typed `thiserror` enum; `anyhow` only in binaries (7.2, 8.5) |
| CLI parsing | hand-rolled `args[1]` indexing, exit always 0 | `clap` derive; exit codes 0 ok / 1 io / 2 usage (7.3, 14.2) |
| Logging | `println!` debugging shipped to prod | `tracing` spans + env filter; `dbg!` only while debugging (7.4, 7.11) |
| Config/data formats | string concat parsing; ad-hoc formats | `serde` derive round-trip; validate at the boundary (7.1) |
| Async spawn | hold guards/`Rc` across `.await`; block a worker with CPU work | copy out + end scope before await; `spawn_blocking` for CPU/FFI (5.11, 8.9) |
| Shared state | `static mut` globals; unlocked shared counters | `Arc<Mutex<T>>` / channels; atomics with stated ordering (5.3–5.7) |
| SQL | `format!("SELECT … {id}")` — injection by construction | parameterized binds only: `query("… = ?").bind(id)` (14.5) |
| Passwords | store plaintext or `sha256(pw)` | salted `argon2` PHC string; verify, never compare hashes by hand (14.6) |
| Money/quantities | `f64` sums; `0.1 + 0.2 == 0.3` checks | integer cents / scaled `i128` fixed-point; `checked_*` arithmetic (16.11) |
| Float equality | `a == b` on computed floats | tolerance: `|a − b| < eps` (16.3) |
| Transfers/multi-step writes | debit-then-credit with bare `+=` (overflow breaks atomicity) | pre-flight both sides with `checked_*`, then commit (12.6) |
| Unsafe code | sprinkle `unsafe` blocks, no justification | one small block per operation + `SAFETY:` comment naming the guarantee (6.12, 8.1) |
| Tests | one happy-path `main` run by eye | `cargo test`: unit + integration + doc-tests; snapshots reviewed, never blanket-accepted (5.12, 7.8) |
| Dependencies | add latest crate for everything; unpinned | vet first (7.14), pin versions, commit `Cargo.lock` for binaries (5.17) |
| Commits/PRs | one giant commit mixing refactor+feature; PR without test | separate refactor/feature commits; every bugfix PR ships its regression test (15.5) |

## The five anti-slop checks (run before moving on)

1. **Compiles clean:** `cargo clippy -- -D warnings` and `cargo fmt --check` pass.
2. **No panic paths:** grep your diff for `unwrap()`/`expect()` outside
   `main`/tests — each surviving one needs a named reason.
3. **Errors are typed:** every `?` converts via `From`; `source()` reaches
   the root cause (run the u08/u13 exercise pattern).
4. **Boundary validation:** untrusted input (args, files, network, floats)
   is validated once at the edge, never trusted inside.
5. **Proven, not hoped:** tests pass from memory (exercise crate green +
   quiz ≥80%), and the exact output was seen, not assumed.

## Worked micro-example (the pattern, end to end)

Task: read a port number from the user. Slop version panics on EOF,
on `"abc"`, on `99999`. Best way (1.13–1.15 + 7.11 composed):

```rust
fn read_port() -> Option<u16> {
    let mut buf = String::new();
    match std::io::stdin().read_line(&mut buf) {
        Ok(0) => None,                       // EOF: no number, no spin
        Ok(_) => buf.trim().parse::<u32>().ok()
            .and_then(|n| u16::try_from(n).ok()),
        Err(_) => None,                      // IO trouble: report, don't panic
    }
}
```

Every row above composes the same way: **boundary → validate → typed
result → no silent failure.** Learn the row, perform it in Do it now,
and your predecessors' slop stays out of your code.
