# Unit 17 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u17-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 17.1)

· MCQ · B ★★** — In egui, where do a window's dragged
position, a scroll area's offset and a text field's cursor survive
between frames?
A. Only in fields you declare on your `App` struct
B. In the widget tree egui retains for you, like Unity's Canvas
C. In egui `Context` memory keyed by widget `Id`, alongside your struct
D. Nowhere — widgets are rebuilt from scratch, so drag state resets each frame

## Q2 (lesson 17.2)

· Predict · B ★** — Iced model, `n = 0`, messages applied in
order: `Inc`, `Inc`, `Dec`, `Dec`, `Dec`. (a) What does `view` display?
(b) `view` is called twice with no message between — can the two
rendered strings differ? Why/why not, in one clause.

## Q3 (lesson 17.3)

· Fix · A ★** — Fresh Tauri 2 scaffold. Rust registers
`greet`; the page's button does
`window.__TAURI__.core.invoke('greet', { name: 'ada' })` and throws
`TypeError: Cannot read properties of undefined (reading 'core')`
before any "command not found". Give the one-line config fix *or*
the one-line import fix that makes the call reach Rust (name which
you'd ship for a bundled app, one clause).

## Q4 (lesson 17.4)

· Write-3 · B ★** — Write the 3 lines instance → adapter →
(device, queue) for **wgpu 31** with `pollster::block_on`, in a fn
returning `Result<_, Box<dyn Error>>`. (The lesson's
`request_device(&desc, None)` form is not accepted.)

## Q5 (lesson 17.5)

· MCQ · A ★** — You uncomment 17.5 verbatim and run it.
What happens on screen and in `integrate`?
A. A window opens and `integrate` runs every frame
B. Nothing: the `App` is dropped unused — no systems, plugins, entities or `.run()`
C. `integrate` runs once, then the program exits
D. A window opens; `integrate` panics on the empty query

## Q6 (lesson 17.6)

· Predict · B ★** — The 17.6 loop advances `x += 2.0` once
per frame. (a) Starting `x = 100.0`, at what `x` is the circle drawn
on the 3rd frame? (b) The same build at 120 fps vs 30 fps: how far
does the circle travel in one second in each case? (c) Name the
macroquad call that fixes (b) without an accumulator.

## Q7 (lesson 17.7)

· Fix · B ★★** — `opened.resize(2, 2, FilterType::Triangle)`
on a 4×2 image yields a 2×1 image, but the thumbnail *must* be
exactly 2×2. One-word fix, and state in one clause why the
Checkpoint's "thumbnail = aspect-preserved, resize = exact dims"
rule misled you.

## Q8 (lesson 17.8)

· Write-3 · A** — In 3 lines (resvg 0.51): parse SVG text
to a tree, build the `Transform` for a 100×100 pixmap **without
distorting** a non-square SVG, render into the pixmap. (`FitTo`
is not accepted.)

## Q9 (lesson 17.9)

· MCQ · B ★** — You build a cpal output stream correctly,
call `.play()`, store nothing (`let _ = stream;` dropped at the
semicolon), and hear silence. Why?
A. cpal needs `Stream::play()` on a *second*, kept handle
B. Dropping the `Stream` stops playback — the handle must live as long as the sound
C. The callback was `FnOnce`, so it fired zero times
D. `default_output_config` must be re-queried per buffer

## Q10 (lesson 17.10)

· Predict · B ★** — `rodio::Decoder::new(r)` where
(a) `r` is garbage bytes, (b) `r` is a valid WAV header declaring
8000 data bytes but the file ends after 1000. For each: does the
failure surface at `Decoder::new`, or later — and if later, where?

## Q11 (lesson 17.11)

· Fix · A** — `pick("game_ecs")` returns
`"std first; …"`. Using 17.11's own match arms, fix the *call*
(one changed line) so it returns `"bevy"`. Then name the design
change (one clause) that would make this class of bug a compile
error.

## Q12 (lesson 17.12)

· Write-3 · B ★★** — Write 3 lines that add a
spiral-of-death guard inside `fixed_step` (cap the accumulator
and/or the steps per frame, dropping excess time). Your guard must
keep the normal case intact: `fixed_step(&mut 0.0, 0.05, 1.0/60.0)`
still runs its usual number of steps.

