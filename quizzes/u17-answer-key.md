# Unit 17 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 17.1)

C. eframe's creator closure returns
    `Result<Box<dyn App>, Box<dyn Error>>`; compiling the lesson's 0.29
    snippet gives E0308 and rustc's own help text suggests wrapping in
    `Ok(...)`. ★ flagship trap: the "fastest path" snippet fails as
    printed.

## Q2 (lesson 17.2)

`"1"`. 0 → Inc → 1 → Inc → 2 → Dec → 1; `view` shows the
    count. (The companion's test asserts exactly this sequence.) The ★:
    the lesson's snippet cannot reach this code — at iced 0.13.1 it fails
    E0061/E0593/E0599 (compiled; see §1/17.2). Predicting the *logic* and
    knowing the *text* is broken are both the lesson now.

## Q3 (lesson 17.3)

** register what the frontend calls:
    `.invoke_handler(tauri::generate_handler![greet])` (and define
    `greet`). One line, as asked.

## Q4 (lesson 17.4)

```text
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default(), None))?;
    ```
    (Shape taken from the repo's own `gui-audio-check` companion, which
    executes the adapter request; `request_adapter` returns `Result` in
    current wgpu.)

## Q5 (lesson 17.5)

C. A `Query` row requires *all* listed components present.
    (`With<Player>`-style filters in the appendix narrow further; the
    base rule is conjunction.)

## Q6 (lesson 17.6)

`104.0`. Frame 1 draws 100, then x→102; frame 2 draws
    102, x→104; frame 3 draws **104**. (Reading the loop order; the
    off-by-one is the point.)

## Q7 (lesson 17.7)

** save as `"thumb.png"`, or add the feature:
    `image = { version = "0.25", features = ["avif"] }`. AVIF is not in
    image 0.25's default feature set; PNG is.

## Q8 (lesson 17.8)

```text
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let tf = tiny_skia::Transform::from_scale(100.0 / tree.size().width(), 100.0 / tree.size().height());
    resvg::render(&tree, tf, &mut pixmap.as_mut());
    ```
    ★ `FitTo` is the stale-API trap: it was removed in resvg 0.51
    (appendix 17.8 still teaches it — see §3).

## Q9 (lesson 17.9)

B. The callback runs on the real-time audio thread;
    blocking or allocating there glitches the stream or deadlocks
    against the very lock you took.

## Q10 (lesson 17.10)

A. `Decoder::new` probes the header and errors there;
    `append`/`sleep_until_end` are never reached.

## Q11 (lesson 17.11)

** `pick("game-ecs")`. The arm key is `"game-ecs"` (hyphen);
    underscore input falls to the default arm — stringly-typed dispatch
    is brittle by design, which is the lesson inside the lesson.

## Q12 (lesson 17.12)

2 steps. (Compiled and ran the lesson's `fixed_step`:
    `steps = 2`, accumulator left 0.016666664.) 0.05 s is three 60 Hz
    ticks on paper; in f32, `1.0/60.0` rounds up just enough that after
    two subtractions the remainder (0.016666664) is less than the step
    (0.016666668) by ~4×10⁻⁹ and the loop stops. ★★ If your paper answer
    was 3, you understood the algorithm and met the float — the lesson
    should have warned you which one it was testing.

