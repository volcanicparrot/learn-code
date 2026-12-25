# Unit 5 — Closed-Book Quiz (20 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u05-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 5.1)

The thread sums `1..=100`.
    After `handle.join()`, what value does the lesson print as `total`?
    A. `100`  B. `5050`  C. `4950`  D. `None`

## Q2 (lesson 5.2)

Why can the scoped threads read `data`
    while `thread::spawn` closures cannot?
    A. scoped threads run on the main thread
    B. `scope` guarantees all its threads finish (join) before borrowed data
       can be dropped, so plain borrows are safe there
    C. `data` is secretly cloned
    D. scoped threads ignore the borrow checker

## Q3 (lesson 5.3)

Make it compile by changing only the
    shared-pointer type (keep the thread code).
    ```text
    fn main() {
        let shared = std::rc::Rc::new(vec![1, 2, 3]);
        std::thread::spawn(move || println!("{:?}", shared)).join().unwrap();
    }
    ```

## Q4 (lesson 5.4)

Two producers send `1,2,3` and
    `4,5,6`; the lesson sorts the collected vec. Final print?
    A. `[1, 2, 3]`  B. `[4, 5, 6]`  C. `[1, 2, 3, 4, 5, 6]`  D. nondeterministic, unsortable

## Q5 (lesson 5.5)

Four threads each add 1 under
    the lock. Final print?
    A. `count = 0`  B. `count = 4`  C. between 1 and 4  D. poisoned-lock panic

## Q6 (lesson 5.6)

A writer panicked while holding the
    write lock. The lesson's approved recovery pattern is:
    A. delete the lock and start over silently
    B. `match lock() { Ok(g) => …, Err(p) => … }` — audit the data, then
       recover the guard via `p.into_inner()` only if it's still consistent
    C. call `lock()` again until it works
    D. `unsafe` transmute past the poison

## Q7 (lesson 5.7)

The lesson's safe default ordering
    for a beginner is:
    A. `Relaxed`  B. `Acquire`  C. `Release`  D. `SeqCst`

## Q8 (lesson 5.8)

```text
    let _fut = async { println!("this does NOT print yet"); };
    println!("created, not run");
    ```
    Output?
    A. both lines  B. `this does NOT print yet` then `created, not run`
    C. only `created, not run`  D. compile error — unused future

## Q9 (lesson 5.9)

Does `std::future::block_on` exist?
    A. yes, since Rust 1.75
    B. no — std ships futures but no executor; you bring a runtime (Tokio etc.)
    C. yes, but only on Windows
    D. yes, as `std::block_on`

## Q10 (lesson 5.10)

`join_pair()` awaits
    `async { 1 }` and `async { 2 }`; `select_first()` races 1 ms vs 60 s sleeps.
    Results?
    A. `(1, 2)` and `"timed out"`
    B. `(1, 2)` and `"slow branch"`
    C. panic and `"timed out"`
    D. `(2, 1)` and `"timed out"`

## Q11 (lesson 5.11)

Restructure this shape so the
    guard is dead before the await (write the corrected 3-line skeleton):
    ```text
    async fn bad(m: &Mutex<i32>) { let g = m.lock().unwrap(); other().await; }
    ```

## Q12 (lesson 5.12)

A passing test contains
    `println!("hello from test");`. Running plain `cargo test`, the output shows:
    A. `hello from test` inline with the pass line
    B. nothing — test stdout is captured; add `-- --nocapture` to see it
    C. a compile warning
    D. the test is marked failed

## Q13 (lesson 5.13)

You change `add` so `add(2, 3)` returns `6`,
    but forget the `///` example still asserts `5`. What catches it?
    A. `cargo build`  B. `cargo clippy`  C. `cargo test` (doc-test fails)
    D. nothing — docs are comments

## Q14 (lesson 5.14)

`dbg!(expr)` returns:
    A. `()`  B. a `String` of the debug text
    C. the expression's own value, unchanged (plus stderr printing)
    D. `Option<expr>`

## Q15 (lesson 5.15)

The CI lint gate in the lesson is:
    A. `cargo clippy` alone
    B. `cargo clippy -- -D warnings` (warnings become errors)
    C. `cargo fmt --check`  D. `cargo audit`

## Q16 (lesson 5.16)

`version = "1"` permits:
    A. only exactly `1.0.0`
    B. `>=1.0.0, <2.0.0` (any 1.x)
    C. `>=1.0.0, <1.1.0`
    D. any future version including 2.x and 3.x

## Q17 (lesson 5.17)

Write the three shell commands:
    (1) show the dependency tree, (2) update within semver, (3) the CI flag
    that builds using only the committed lockfile.

## Q18 (lesson 5.18)

`cargo package` vs `cargo publish`:
    A. identical — both upload
    B. `package` builds/previews the upload tarball locally; `publish` uploads it
    C. `package` uploads; `publish` only previews
    D. `package` is for binaries only

## Q19 (lesson 5.19)

The one-line benefit the lesson claims:
    A. each member gets its own `Cargo.lock`
    B. one lockfile (and shared target/build cache) for all members
    C. workspaces compile without `Cargo.toml`
    D. members cannot depend on each other

## Q20 (lesson 5.20)

Inside `run()`, write the
    three lines that take the first CLI argument or return
    `Err(CliErr::Usage("usage: wordcount <file>".into()))`.

**Unit 6 — Advanced Language**

