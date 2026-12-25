# Unit 18 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u18-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 18.1)

`Vec` lives in which layer, and what must exist
    before it works?
    A. `core`; nothing  B. `alloc`; a registered global allocator
    C. `std`; an OS  D. `alloc`; `#[panic_handler]`

## Q2 (lesson 18.2)

A library crate defines its own
    `#[panic_handler]`, and the binary also depends on `panic-halt`.
    Building the final binary gives:
    A. a warning only  B. a duplicate-panic-handler link error
    C. the library handler wins silently  D. it compiles; handlers merge

## Q3 (lesson 18.3)

`mirror` returns `Result<(), O::Error>` but maps
    the *sensor's* error through `unreachable!()`. Rewrite the signature
    (and the error line) so a sensor error propagates to the caller
    instead of panicking. Two changed lines maximum.

## Q4 (lesson 18.4)

In three lines: spawn the §18.4 `blink`
    task from `main`, then park `main` forever without busy-waiting.

## Q5 (lesson 18.5)

Which one-liner is correct?
    A. RTIC = cooperative futures; Embassy = preemptive priorities
    B. RTIC 2's `#[init]` returns `(Shared, Local, Monotonics)`
    C. RTIC = preemptive interrupt priorities with static, lock-analyzed
    sharing; Embassy = cooperative async state machines
    D. both run one OS thread per task

## Q6 (lesson 18.6)

§18.6's `collect_frame(&[7u8; 65])` (capacity
    64) returns:

## Q7 (lesson 18.7)

Firmware code: `defmt::debug!("frame={:?}", s);`
    fails to compile because `Sample` has no `Format` impl in scope.
    Fix it with one changed line (the lesson's derive line counts as the
    fix if you add it — say where).

## Q8 (lesson 18.8)

Write the three lines of
    `.cargo/config.toml` that make plain `cargo run --release` flash an
    STM32F407 over probe-rs.

## Q9 (lesson 18.9)

The `unsafe` invariant for `Mmap::map` is:
    A. the `File` handle must outlive the `Mmap`
    B. nobody may mutate or truncate the file for the mapping's whole
    lifetime, or the `&[u8]` becomes invalid (SIGBUS/UB on Unix)
    C. the file must be opened read-write
    D. the mapping must be flushed before drop

## Q10 (lesson 18.10)

§18.10's `run_until_signal`, compiled and run
    on this Windows host (the `#[cfg(windows)]` block sets nothing). The
    user presses Ctrl-C. What happens to "shutdown clean"?
    A. it prints  B. the process is terminated by the OS default; the
    message never prints  C. the loop exits via the flag  D. it hangs

## Q11 (lesson 18.11)

`#[repr(packed)] struct H { kind: u8, len: u16 }`
    — `let r: &u16 = &h.len;` fails E0793. Fix it in one line so `r_len_shown`
    below compiles and prints the value.
    ```text
    let len = /* your one line */; println!("{len}");
    ```

## Q12 (lesson 18.12)

Contrary to §18.12's checkpoint, write
    three lines that, on **stable** rustc 1.100.1 with no `#![feature]`,
    create a `Vec<u8>` carrying a custom (counting) allocator per
    container, and push one byte.

