# Unit 17 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 17.1)

— C.** egui is immediate-mode for *drawing*, but widget
state with an `Id` (window drag, scroll, text cursor) persists in
`Context` memory between frames — eframe 0.38 even gates persisting
it behind `persist_egui_memory` **[docs]**. ★★ A is the lesson's
Gotcha overclaim ("state lives in *your* struct, not in widgets") —
true for app state, false for widget state; B is the retained-tree
(UGUI) instinct the heading exists to break; D is the overcorrection.

## Q2 (lesson 17.2)

— (a) `"-1"`.** 0→1→2→1→0→−1; `view` formats `n`
**[compiled: std analog; companion source test asserts the
3-message prefix → 1]**. (b) No — `view(&self)` cannot mutate `n`, so repeated calls
with no intervening `update` render identically (the fresh `String`
allocates, but the *value* is pure) ★. This is precisely the
discipline MonoBehaviour lacks: in Unity two `OnGUI` passes can
disagree because anything may mutate between them.

## Q3 (lesson 17.3)

—** ship the import: `import { invoke } from
'@tauri-apps/api/core'` and call `invoke('greet', { name: 'ada' })`.
The config alternative is `"app": { "withGlobalTauri": true }` in
`tauri.conf.json`, which injects `window.__TAURI__` **[docs: Tauri v2
config reference]**. (Bundled apps should import — global injection
exposes the IPC surface to any script in the page; either way the
error is *missing injection*, not a missing command.) ★ The lesson's
snippet assumes the global exists by default; in Tauri 2 it doesn't.

## Q4 (lesson 17.4)

—**
```text
let instance = wgpu::Instance::default();
let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))?;
let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))?;
```
wgpu 31 `request_device` takes one `&DeviceDescriptor` argument
and returns `Result<(Device, Queue), RequestDeviceError>` **[docs:
wgpu 31.0.1]** — the lesson's `(&desc, None)` two-arg form (and its
Quick-check "answers" copied from it) fails E0061 against 31 ★.
`request_adapter` likewise returns `Result`, hence the `?`s.

## Q5 (lesson 17.5)

— B.** `App::new()` is built and discarded; no
`add_systems`, no plugins, no spawn, no `.run()` — the process just
prints its shape line. ★ Unity auto-runs every `MonoBehaviour` on
an active GameObject; Bevy runs *only* what you register, and this
snippet registers nothing. (Fix shape: `App::new().add_plugins(DefaultPlugins)
.add_systems(Startup, setup).add_systems(Update, integrate).run()`
with `setup` spawning `(Transform, Velocity)`.)

## Q6 (lesson 17.6)

— (a) 104.0** (draw-then-advance order: 100, 102, **104**)
**[compiled]**. (b) 30 fps → 60 px/s; 120 fps → 240 px/s
**[compiled analog]** — speed is bought in frames, not seconds ★.
(c) `get_frame_time()` (macroquad) as the per-frame dt:
`x += 120.0 * get_frame_time();` (or the 17.12 accumulator if the
motion must be fixed-step). This is `Time.deltaTime`'s exact
counterpart and the lesson's snippet never calls it.

## Q7 (lesson 17.7)

— `resize_exact`.** `resize` fits *within* the bounds
preserving aspect (4×2 → 2×1); `resize_exact` forces 2×2
**[compiled, image 0.25.10]**. ★★ The Checkpoint's pairing is
backwards: the aspect-preserving pair is `thumbnail`/`resize`
(they differ in filter/speed — pixel (0,0) red 20 vs 29 in my
probe), and exactness belongs to a third method the lesson
never names.

## Q8 (lesson 17.8)

—**
```text
let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())?;
let s = (100.0 / tree.size().width()).min(100.0 / tree.size().height());
resvg::render(&tree, tiny_skia::Transform::from_scale(s, s), &mut pixmap.as_mut());
```
Uniform `s` letterboxes instead of stretching **[compiled: the
lesson-recipe non-uniform scale puts red at (50,75) of a 200×100→100×100
render]**. ★ `FitTo` was removed in resvg 0.51; scaling lives in
the `Transform` (companion comment, lines 51–57, verified by the
passing `svg_renders_to_png` test).

## Q9 (lesson 17.9)

— B.** cpal's `Stream` is RAII: the callback thread lives
as long as the handle; `let _ = stream;` drops it at the semicolon
and playback stops — keep it bound (`let _stream = …;`) for the
sound's lifetime **[docs: cpal UPGRADING — "dropping the stream
still halts immediately"; 0.18 also returns streams paused on every
backend, so `.play()` is required]**. ★ The Unity instinct ("AudioSource owns its
clip") is exactly wrong here, and 17.9 never warns. (Version
footnote for the marker: on cpal 0.18 `build_output_stream` takes
`StreamConfig` by value + `timeout: Option<Duration>` with a
`SizedSample` bound **[docs]**, not 0.15's `&config`.)

## Q10 (lesson 17.10)

— (a) at `Decoder::new`:** garbage fails the header probe
and returns `Err` before `append` is reached (the lesson's Quick
check is right *for this half*). (b) **later:** a valid header
constructs fine; the shortfall surfaces during iteration/playback
as a short stream (and, for broken payloads, a decode error from
the source iterator) — the "import error vs streaming error" split
a Unity dev knows from `AudioClip` loading does not exist here ★.
**[compiled: fresh rodio 0.23 probe — garbage → `Err` at
construction; header-valid/truncated (declares 8000 samples, 1000
present) → `Ok` claiming 1 s duration, iteration yields only 1000
samples.]** Version footnote: current
rodio (0.21+) removed `OutputStream::try_default`/`Sink::try_new`;
the 0.23 spellings are `OutputStreamBuilder::open_default_stream()?`
→ `Player::connect_new(stream.mixer())` **[docs: rodio UPGRADE]**.

## Q11 (lesson 17.11)

—** `pick("game-ecs")` (hyphen; the underscore falls to
the default arm) **[compiled]**. Design fix: an `enum Job { … }`
(or consts) so a misspelled/underscore key is E0433/E0599 at
compile time instead of a silent default-arm string at runtime ★.

## Q12 (lesson 17.12)

—**
```text
*acc = (*acc + frame_dt).min(0.25);
while *acc >= step && steps < 5 { *acc -= step; steps += 1; }
if steps == 5 { *acc = 0.0; }
```
**[compiled: normal 0.05 s frame still runs 2 steps (the f32 trap);
a 10 s hitch runs 5 capped steps with the accumulator dropped to
0 instead of 600 uncapped steps.]** ★★ Both halves are traps the
heading half-teaches: the *uncapped* shipped loop is the
spiral-of-death bug, and the "usual number of steps" for 0.05 s is
**2, not 3**, because f32 `1.0/60.0` rounds up (remainder
0.016666664 < step 0.016666668) — an f64 accumulator gives the
paper answer 3 **[compiled]**.

---

