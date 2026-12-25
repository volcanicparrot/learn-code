# Unit 17 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u17-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 17.1)

The §17.1 snippet
    (`eframe::run_native("demo", opts, Box::new(|_| Box::new(App { count: 0 })))`
    at `eframe = "0.29"`) fails with E0308. The creator closure must return:
    A. `Box<App>`  B. `Box<dyn App>`  C. `Result<Box<dyn App>, Box<dyn Error>>`
    D. `App`

## Q2 (lesson 17.2)

Ignoring whether it compiles, run the §17.2
    logic by hand: `Model { n: 0 }`, apply `update(Inc)`, `update(Inc)`,
    `update(Dec)`. What does `view` display?

## Q3 (lesson 17.3)

The Rust side registers
    `tauri::generate_handler![add]` and defines `fn add(...)`. The
    frontend button runs
    `window.__TAURI__.core.invoke('greet', { name: 'ada' })` and throws
    "command greet not found." Fix it with one changed line.

## Q4 (lesson 17.4)

Write the three `pollster::block_on` lines
    that go instance → adapter → (device, queue), in the form the
    `gui-audio-check` companion uses.

## Q5 (lesson 17.5)

A system takes
    `Query<(&mut Transform, &Velocity)>`. For an entity's row to appear
    in the iteration, the entity must have:
    A. `Transform` only  B. `&Velocity` only  C. both `Transform` and
    `Velocity`  D. either one

## Q6 (lesson 17.6)

In §17.6's loop the circle is drawn at `x`,
    then `next_frame().await`, then `x = (x + 2.0) % 800.0`. Starting
    `x = 100.0`, at what `x` is the circle drawn on the third frame?

## Q7 (lesson 17.7)

`img.save("thumb.avif")` returns an
    unsupported-format error. Fix it (either the filename or one
    Cargo.toml line) so the save succeeds.

## Q8 (lesson 17.8)

In three lines, using the resvg 0.51 API
    (§17.8 main): parse SVG text to a tree, build the scale transform for
    a 100×100 pixmap, render into the pixmap.

## Q9 (lesson 17.9)

Why must a cpal output callback never allocate,
    lock, or print?
    A. the compiler forbids it  B. it runs on the real-time audio thread;
    blocking/allocation can glitch or deadlock the stream  C. cpal
    panics on any allocation  D. callbacks are `FnOnce`

## Q10 (lesson 17.10)

`let src = rodio::Decoder::new(file).unwrap();`
    where `song.ogg` is corrupt. The failure surfaces:
    A. at `Decoder::new`  B. at `sink.append`  C. at `sleep_until_end`,
    after partial playback  D. never — rodio plays silence

## Q11 (lesson 17.11)

`pick("game_ecs")` returns the default arm
    `"std first; …"`. Using §17.11's own match arms, fix the *call* (one
    changed line) so it returns `"bevy"`.

## Q12 (lesson 17.12)

`fixed_step(&mut acc, 0.05, 1.0 / 60.0)`
    with `acc = 0.0`: how many steps does the `while` loop run?
    (*Rotation bent here: this float trap is the heading's real lesson.*)

**Unit 18 — Systems, `no_std` & Embedded

