# Unit 18 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 18.1)

B. `Vec` is `alloc`; it needs a registered global
    allocator (in `core`-only code: supplied by the binary/runtime, or
    not at all — cf. heapless, 18.6).

## Q2 (lesson 18.2)

B. Two `#[panic_handler]`s (or a handler plus panic-halt's)
    is a duplicate lang-item error at link time. Libraries never define
    one; the final binary supplies exactly one.

## Q3 (lesson 18.3)

```text
    fn mirror<I: InputPin, O: OutputPin>(sensor: &I, led: &mut O)
        -> Result<(), MirrorError<I::Error, O::Error>> {
        if sensor.is_high().map_err(MirrorError::Sensor)? { led.set_high()? } else { led.set_low()? }
        Ok(())
    } // with a two-variant error enum; led error maps via From or explicit match
    ```
    The point: two different error types cannot share one `?` without a
    combined error type — `unreachable!()` was hiding exactly that.

## Q4 (lesson 18.4)

```text
    spawner.spawn(blink(led)).unwrap();
    core::future::pending::<()>().await;
    ```
    (Third line variant: loop awaiting a channel.) ★ `'static`/`Send`
    args and the single-threaded executor are the trap; a blocking delay
    inside a task starves everything else.

## Q5 (lesson 18.5)

C. B is the trap: the `(Shared, Local, Monotonics)` tuple
    is RTIC 1.x; RTIC 2 declares monotonics separately. (See §1/18.5 —
    the lesson's own snippet mixes the two.)

## Q6 (lesson 18.6)

`Err(7)`. (Compiled against real heapless 0.8.0 outside
    the repo: the 65th byte is handed back, buffer keeps 64.)

## Q7 (lesson 18.7)

** add `#[derive(defmt::Format)]` on `Sample` (the lesson's
    own derive line, placed on the struct). Without it, `{:?}` has no
    `Format` impl. If instead you format manually, use the defmt
    specifiers: `defmt::debug!("adc={=u16}", s.millivolts)`.

## Q8 (lesson 18.8)

```

**Do it now (60 seconds, before scrolling):** put `runner` in `.cargo/config.toml`, run `cargo run
toml
    [build]
    target = "thumbv7em-none-eabihf"
    [target.thumbv7em-none-eabihf]
    runner = "probe-rs run --chip STM32F407VGTx"
    ```
    (Chip name must match your board.)

## Q9 (lesson 18.9)

B. That sentence *is* the invariant. A is the popular
    misconception (memmap2 does not borrow the `File`); C and D are
    invented. ★ Bonus trap from §1: `count_marker(path, b"")` panics in
    `windows(0)` — verified — so the lesson's wrapper needs a length
    guard its signature doesn't advertise.

## Q10 (lesson 18.10)

B. With an empty `#[cfg(windows)]` block nothing sets the
    flag; Ctrl-C kills the process by OS default and "shutdown clean"
    never prints. (On Unix the same code prints it — the cfg is the
    whole difference.)

## Q11 (lesson 18.11)

** `let len = h.len;` (copy the field out by value; then use
    the local). Taking `&h.len` on a `#[repr(packed)]` struct is E0793 —
    verified: "reference to field of packed struct is unaligned." For
    raw-pointer contexts the equivalent is `ptr.read_unaligned()`. ★

## Q12 (lesson 18.12)

```text
    let mut v: Vec<u8, Counting<System>> = Vec::new_in(Counting(System));
    v.push(7);
    ```
    with the lesson's own `Counting<A>(A)` + `unsafe impl Allocator`
    block above it. (Compiled and ran on stable 1.100.1: `Vec = [7]`,
    counting wrapper over two pushes reads 8 bytes. No `#![feature]`
    anywhere.) ★★ The §18.12 checkpoint answer ("no — nightly needed")
    is wrong for this toolchain; rustc itself warns the feature "has been
    partially stabilized since 1.100.0."

---

