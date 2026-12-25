# Wave 3 — Unity Developer Review: Unit 17 (GUI, Graphics & Games)

**Persona:** 26, Unity C# game developer, 4 years shipping indie games.
Mono/IL2CPP literate, ECS-aware (DOTS: ISystem/Burst jobs, archetype
chunks, EntityCommandBuffer), allergic to hand-wavy rendering claims,
new to Rust. I read `Update()`/`FixedUpdate()`/`OnGUI`/UGUI-Canvas and
ScriptableRenderer code for a living; `cargo add` examples that don't
compile are where I stop trusting a course.

**Read completely:** `rust/lessons/u17-gui-games.md` (main lessons
17.1–17.12; the appendix is now trimmed to one kept lesson — the
17.12 fixed-timestep deep example only, the other eleven appendix
drafts deleted — noted in §1/§4 where stale references to deleted
appendix material survive), `rust/lessons/u9-operators-patterns.md`
(skim for pattern completeness, §1 tail), `companions/gui-audio-check/
src/lib.rs`, `companions/gui-audio-check/src/bin/macroquad_demo.rs`,
`companions/media/src/lib.rs`, plus both companion `Cargo.toml`s for
the pins the lessons actually ship against.

**Method:** claims marked **[compiled]** were compiled/run outside the
repo with rustc/cargo 1.100.1, edition 2024 (std probes in
`%TEMP%\opencode\wave3-u17-probes\`, a fresh media probe crate, a
fresh rodio 0.23 probe crate, and `cargo test` on a temp copy of
the media companion (2/2 passed; the gui-audio-check copy test was
attempted but inconclusive — killed after prolonged package-cache
lock contention with concurrent cargo jobs, having reached only
early dependency compilation, so no gui-companion result is claimed
below beyond what docs/source show); `PATH` prepended
`F:\learn-code\.toolchain\mingw64\bin`, `CC=gcc`). Claims marked
**[docs]** are from the pinned version's docs.rs/UPGRADE pages.
Unmarked claims are textual. Lesson files were not edited; this report
is the only artefact.

**Verdict in one line:** §17.7/§17.8 (image/resvg, executed in the
`media` companion) are the only headings whose code I ran verbatim and
believed — and even 17.7's checkpoint and Quick-check answer teach two
facts my probe disproves. Everything GUI/game-facing (17.1–17.6,
17.9–17.10) pins versions the companions no longer use, so the
learner's first `cargo add` (latest) lands on APIs the commented
snippets don't match, while the pins printed in the lessons
(eframe 0.29, cpal 0.15, rodio 0.20, bevy 0.15) are matched by no
companion at all — bevy and tauri are not compile-checked anywhere in
the repo (`gui-audio-check/src/lib.rs:6` says so itself).

Severity tags: **WRONG** = false for the code/version shown;
**IMPRECISE** = half-true, misleading without the omitted caveat;
**OK** = verified. "Warns?" = does the lesson explicitly warn against
the Unity/C# instinct that misleads here.

---

## 1. Transfer / confusion log (per heading 17.1–17.12)

### 17.1 `egui` Immediate Mode

- **Unity instincts that mislead:** (a) UGUI Canvas = retained widget
  tree you author once in the Editor and tweak live; egui has no
  authored tree, but it is *not* stateless either (below). (b) Unity
  IMGUI (`OnGUI`/`GUILayout`) is the closest cousin and the lesson
  never names it — a Unity dev will pattern-match egui to UGUI and
  go hunting for a Canvas/Prefab that doesn't exist. (c) MonoBehaviour
  fields mutated in `Update()` ≈ `self.count += 1` in `ui()` — that
  part transfers fine.
- **IMPRECISE:** "**Idea:** … no widget tree to keep in sync." and
  "**Gotcha:** state lives in *your* struct, not in widgets" — egui
  keeps window positions, scroll areas, text-edit cursor/selection,
  drag state and `Id`-keyed memory in the `Context` between frames
  (eframe 0.38 exposes this directly: `persist_egui_memory` toggles
  persisting "window positions etc" **[docs: eframe 0.38.1 trait App]**).
  "Design state first" is right for *app* state; widget-ephemeral
  state living in egui memory is never mentioned, so a Unity dev who
  resets their struct will be surprised the window stays dragged.
- **WRONG (self-contradiction):** the Quick check says "The §17.1
  snippet (`eframe::run_native("demo", opts, Box::new(|_| Box::new(App
  { count: 0 })))` at `eframe = "0.29"`) fails with E0308" — but the
  snippet as printed (line 28) already contains `Ok(Box::new(App…))`
  and is correct for 0.29 **[docs: eframe 0.29.1 `run_native` example
  is exactly `Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc))))`]**.
  The Quick check misquotes its own snippet (drops the `Ok`), then
  grades the learner on the misquote. The flagship ★ trap is
  mislabelled: the printed code is fine at 0.29; the *quoted* code
  in the question is what fails.
- **Version fork (the real trap, unflagged in the snippet):** the
  lesson pins `eframe = "0.29"` with `fn update(ctx, frame)` +
  `CentralPanel`; the companion pins 0.38.1 where `App::update` no
  longer exists — `fn ui(&mut self, ui: &mut Ui, frame: &mut Frame)`
  is the *required* method **[docs: eframe 0.38.1 trait App]**.
  `cargo add eframe` today gives 0.38: the learner's first compile of
  the commented 17.1 code fails with a missing-`ui` error, not the
  E0308 the Quick check dramatises. Warns? **No** (the parenthetical
  on line 15 gestures at it; the snippet itself never says which
  version its `update` signature belongs to at the point of use).

### 17.2 `iced` (Elm Architecture)

- **Unity instincts that mislead:** MonoBehaviour authority — any
  script mutates any state from `Update`. Iced's discipline (only
  `update` mutates, enforced by `view(&self) -> Element`) is the
  exact inverse; the lesson states this well. DOTS transfer is
  partial: Elm messages ≈ events, but there is no `IJob` parallelism
  story and no `Task` back-pressure mentioned.
- **IMPRECISE:** "pure `view(&self)`" — the shipped view
  `text(format!("{}", self.n))` allocates a fresh `String` every
  view call; fine for a counter, but "pure" will be read by a Unity
  dev as "free/zero-alloc" and it isn't. More importantly the
  shipped `view` contains **no buttons**: nothing ever emits
  `Msg::Inc`/`Msg::Dec`, so the Try-it ("Inc/Dec counter + reset
  button") cannot be built by uncommenting — the learner must write
  the whole widget wiring (which iced API emits a message from a
  button press, `on_press(Msg::Inc)`?) from outside the lesson.
- **Version note:** the commented code is labelled 0.14
  ("0.13's 4-arg run() no longer exists") and the companion (0.14.0,
  `iced::application("counter", Model::update, Model::view).run()`)
  is the real shape; the "derive Default for Model" requirement is
  buried in a trailing comment (line 72), not at the struct. A
  learner pinning `iced = "0.13"` from an older blog post-cycle hits
  E0061/E0593/E0599 — the lesson's own Quick check concedes this —
  but nothing in 17.2 says "pin 0.14 or don't start."
- **OK:** the logic (0 →Inc→Inc→Dec→ 1) **[compiled: std analog;
  the companion's source test `iced_model_logic_runs` asserts
  `n == 1`]**.
  Warns? **Partial** (update-only mutation stated; zero-emitter view
  and pin requirement not).

### 17.3 Tauri (Web Frontend + Rust Backend)

- **Unity instincts that mislead:** Unity WebView/embedded Chromium
  plugins, Electron/Node assumptions (full Node APIs in the
  frontend), and "permissions are a manifest checkbox". Tauri 2 has
  no Node; the frontend is a static page and *every* privileged call
  crosses `invoke` under an ACL.
- **WRONG/IMPRECISE:** the frontend line
  `window.__TAURI__.core.invoke('greet', …)` only exists if the app
  config sets `withGlobalTauri: true`; by default Tauri 2 does
  **not** inject `window.__TAURI__`**[docs: Tauri v2 config
  reference — "Whether we should inject the Tauri API on
  `window.__TAURI__`"]**. On a fresh scaffold the snippet's frontend
  throws `Cannot read properties of undefined` before any command
  mismatch — the lesson never mentions `withGlobalTauri`, importing
  `invoke` from `@tauri-apps/api/core`, or the capabilities files
  Tauri 2 uses instead of putting permissions in `tauri.conf.json`
  (the Checkpoint's claim). Also missing: `generate_context!()`
  reads `tauri.conf.json` at compile time and needs the `tauri-build`
  `build.rs`; none of that is in the snippet. And since tauri is
  compile-checked **nowhere** in the repo (companion header, line 6),
  every line of 17.3 is unverified prose. The Try-it's "measure
  bundle vs Electron baseline in README" cites no numbers.
  Warns? **No.**

### 17.4 `wgpu` (Clear + Triangle)

- **Unity instincts that mislead:** everything. A Unity dev expects
  a render pipeline graph, shader materials, a scene/camera to
  submit work against. wgpu gives none of that: manual
  instance→adapter→device→surface, WGSL by hand, command encoder
  lifetimes and queue submit by hand, winit event-loop ownership by
  hand. The lesson's one-line pipeline ("instance → adapter →
  device/queue → surface → render pass") omits the window/event
  loop, surface configuration (format/size/present mode/desired
  max frame latency), `get_current_texture` acquisition and the
  `Outdated`/`Lost` surface states a shipped Unity game handles via
  the engine.
- **WRONG on current wgpu:** the commented chain
  `adapter.request_device(&Default::default(), None)` — on wgpu
  31.0.1 (the companion pin) `request_device` takes **one**
  argument, `desc: &DeviceDescriptor<'_>`, and returns
  `Future<Output = Result<(Device, Queue), RequestDeviceError>>`
  **[docs: wgpu 31.0.1 Adapter::request_device]**. The two-argument
  `(desc, None)` form the lesson *and its Quick-check answer*
  teach is the pre-0.20-ish signature; pasted into a fresh
  `cargo add wgpu` project it is E0061. Worse, the Quick-check
  answer claims "(Shape taken from the repo's own `gui-audio-check`
  companion…)" for lines including a `request_device` call the
  companion **does not contain** — `request_adapter_name()` stops
  at the adapter (lines 74–80). The answer's provenance claim is
  false.
- **IMPRECISE/wrong pseudocode:** "encoder.begin_render_pass(…).
  set_clear_color(…)" — there is no `set_clear_color` builder
  method in that shape; a clear is `load: LoadOp::Clear(color)`
  inside a `RenderPassDescriptor` colour attachment. And
  "Triangle adds: bind group layout + shader module + draw(3,..)"
  — a plain WGSL triangle needs a shader module and pipeline, no
  bind-group layout at all (bind groups appear with uniforms/
  textures). A rendering-literate reader will smell both.
- **IMPRECISE:** "**Gotcha:** validation errors are your debugger —
  enable `validation` feature early." Validation in wgpu is not a
  cargo feature you flip in `Cargo.toml`; debug builds enable
  `InstanceFlags::DEBUG` (and Vulkan validation layers) by default,
  with `VALIDATION`/GPU-based validation as instance flags
  **[docs: wgpu debugging guide]** — the lesson names no flag, no
  `InstanceDescriptor`, no error-handler/uncaptured-error hook, so
  the advice is unactionable as written.
- No version pin is printed in 17.4 at all (the flagpost SNIP line
  says only "needs wgpu + winit"). Warns? **Partial** (validation
  intent stated; every mechanical claim above unguarded).

### 17.5 `bevy` ECS Basics

- **Unity/DOTS instincts that mislead:** (a) DOTS `ISystem` Burst
  jobs with `IJobEntity`/`EntityCommandBuffer` deferred playback ≈
  Bevy systems only superficially: Bevy systems are plain fns run
  by a scheduler that may parallelise non-conflicting ones, spawns/
  despawns via `Commands` are deferred to a sync point (a Unity dev
  expecting `Instantiate` immediacy will deref a not-yet-spawned
  entity), and there is no Burst by default. (b) MonoBehaviour
  auto-discovery: in Unity a component on a GameObject "just runs";
  in Bevy nothing runs until registered. The lesson never says
  this, and its own snippet demonstrates the false version (below).
- **WRONG (snippet teaches a no-op):** the *uncommented* code
  `fn main() { let _ = App::new(); println!(…) }` builds an `App`,
  discards it, registers no system, adds no plugins, spawns no
  entity, and never calls `.run()`. It compiles (at 0.15) and does
  precisely nothing — the opposite of the Try-it's promise ("one
  entity + integrate system + `window` plugin; move it with V"):
  a window plugin alone gives no window (that takes the full
  `DefaultPlugins` group / winit plugin), `integrate` is never
  `add_systems`-ed, and no entity ever receives
  `Velocity`+`Transform`. A DOTS-literate reader spots in ten
  seconds that the wiring — the entire point of the heading — is
  absent. Bevy is compile-checked nowhere in the repo.
- **IMPRECISE:** "entities are ids" — Bevy `Entity` is a
  generation-checked bit-packed handle; stale handles after despawn
  are a designed failure mode worth one clause. "`time.delta_secs()`"
  is correct for 0.15 and still present in later docs, but with no
  pin honoured by any companion the learner's `cargo add bevy`
  (newer major) meets renamed bundles (`SpriteBundle` split,
  `Message`/`Event` split in 0.17) unannounced. The Quick check
  (Query = conjunction, answer C) is **OK** and is the best sentence
  in the heading. Warns? **No.**

### 17.6 `macroquad` 2D Loop

- **Unity instincts that mislead:** `Time.deltaTime` in `Update()`
  (the snippet advances `x += 2.0` per *frame*, so the circle's
  speed is refresh-rate-dependent — **[compiled: 2 px/frame =
  60 px/s at 30 fps, 240 px/s at 120 fps]**; the Try-it gestures at
  "fixed dt from 16.10-style accumulation" but the shipped loop
  teaches the frame-count habit), Canvas/SpriteRenderer retained
  scene (macroquad redraws everything; the checkpoint says this
  well), and world-space y-up (macroquad defaults to screen-space,
  origin top-left, y-down — never stated).
- **IMPRECISE (terminology):** the fallback `println!` calls the
  loop "draw calls per frame". To a rendering-literate dev
  "draw calls" means GPU submissions; macroquad batches immediate
  draws internally. Small, but this persona notices.
- **OK:** the loop-order Quick check (frame 3 draws 104.0)
  **[compiled: std analog prints 100, 102, 104, 106]**; the
  companion bin is the same loop shape as the lesson fence. The honesty gap is scope, covered in §3:
  no input, camera, texture, text-loading or audio appears, so
  "fastest to 'something moves on screen'" is true exactly once —
  for a circle. Warns? **Partial** (retained-vs-immediate yes;
  dt/refresh-rate and y-down no).

### 17.7 `image` Crate IO

- **Unity instincts that mislead:** `Texture2D` (GPU-resident,
  `SetPixels` uploads, mipmaps, readable-flag copies). `image` is
  CPU pixel buffers with format dispatch by extension/content;
  there is no GPU upload, no mips, and `DynamicImage` is a CPU
  canvas — a Unity dev budgeting "just upload it like a texture"
  will discover the copy. `img.enumerate_pixels_mut()` ≈ `GetPixels`
  is the right transfer and the lesson lands it.
- **WRONG (checkpoint):** "**Checkpoint:** `thumbnail` vs `resize`?
  *(aspect-preserved fit vs exact dims)*" — `DynamicImage::resize`
  **also** preserves aspect ratio (fits within the bounds);
  exact-dims is `resize_exact`. **[compiled, image 0.25.10:
  4×2 `resize(2,2)` → (2,1); `resize_exact(2,2)` → (2,2);
  `thumbnail(2,2)` → (2,1) but with a different filter result
  (pixel(0,0) red 20 vs 29) — thumbnail is the fast approximation,
  resize the filtered fit, exactness is a third method.]** The
  checkpoint teaches the distinction between the wrong pair.
- **WRONG (Quick-check premise):** "`img.save("thumb.avif")` returns
  an unsupported-format error… AVIF is not in image 0.25's default
  feature set." **[compiled, image 0.25.10 default features:
  `default-formats` includes `avif` (encode); `save("*.avif")`
  returns `Ok`, writes a 294-byte file — but `image::open` of it
  then fails `Unsupported(Exact(Avif))` because the *decoder*
  (`avif-decoder` feature) is not default.]** The real trap is
  encode/decode asymmetry, which is more interesting than the
  printed one and exactly backwards: the save the lesson says
  fails *succeeds*, and the reopen the lesson never mentions is
  what breaks. The Gotcha's "missing feature = runtime format not
  supported" is thus half-true for decode, false for this encode.
- **OK:** the promoted snippet itself (gradient, `thumbnail(2,2)`
  → (2,1), exactly 1 strongly-red pixel) **[compiled: media
  companion tests pass in the temp copy, 2/2]**. The
  `((x * 40) as u8).min(255)` cast-before-min idiom only survives
  because x ≤ 3; at x ≥ 7 the cast wraps before `.min` can help —
  worth one clause for a C# reader used to saturating clamps.
  Warns? **Partial** (feature-flag gotcha exists, but both of its
  concrete claims are wrong as shown).

### 17.8 `resvg` / `tiny-skia`

- **Unity instincts that mislead:** CanvasImporter/SVG importers
  that hand you a texture + sprite; here you own a CPU `Pixmap`
  and must upload/encode yourself (`encode_png()`). The
  parse-then-render split (`usvg::Tree` first, raw text never
  rendered) is stated clearly and is the heading's real lesson.
- **IMPRECISE:** the scale transform
  `from_scale(width/size.width(), height/size.height())` is
  non-uniform whenever the SVG aspect ≠ pixmap aspect: **[compiled:
  a 200×100 red SVG rendered into 100×100 puts red at pixel (50,75)
  — stretched, not letterboxed.]** The lesson presents this as
  *the* scaling recipe with no aspect-preservation variant
  (`min` of the two scales), so the first icon a learner renders
  at the wrong aspect silently distorts.
- **STALE:** the Quick-check answer's ★ note — "`FitTo` … was
  removed in resvg 0.51 (appendix 17.8 still teaches it — see §3)" —
  points at an appendix lesson that no longer exists (appendix
  trimmed to the single 17.12 deep example). The dangling
  cross-reference is a leftover of the trim; the main text itself
  is correct on 0.51 (**[compiled: media companion `svg_renders_to_png`
  passes; PNG magic bytes verified in my probe]**). Warns?
  **Yes** on parse-first; **No** on aspect distortion.

### 17.9 `cpal` Audio Output

- **Unity instincts that mislead:** FMOD/Wwise/AudioSource — you
  hand the engine a clip and a handle and it plays; lifetime is
  the engine's. cpal's `Stream` is RAII: drop it and the callback
  stops. **The keep-the-`Stream`-alive trap — the single most
  common cpal beginner failure — is never mentioned**, and the
  snippet never builds a stream at all (it prints the default
  config and discards a fn-pointer tuple). A Unity dev will store
  nothing, hear silence, and have no sentence in the lesson to
  explain why.
- **Version drift (IMPRECISE):** lesson prints `cpal = "0.15"` and
  a `SupportedStreamConfig` flavour of the API; the companion pins
  0.18.2, where `Device::name()` is gone (`description().name()`,
  companion comment lines 90–93) and `build_output_stream` takes
  the config **by value** + a `timeout` arg (`SizedSample` bound)
  **[docs: cpal 0.18 UPGRADING]**, vs 0.15's `&config`. `cargo add
  cpal` (0.18) + the lesson's mental model = signature errors at
  the first callback the Try-it asks for. The Checkpoint also
  conflates `SupportedStreamConfig` (what the device offers) with
  `StreamConfig` (what you commit to) — for a dev who has only
  seen Unity's opaque `AudioConfiguration`, that distinction is
  the heading and it isn't drawn.
- **OK:** the realtime-callback Quick check (answer B) and the
  "never block/allocate" Gotcha are correct and well-aimed.
  Warns? **Partial** (callback discipline yes; Stream lifetime and
  version no).

### 17.10 `rodio` / `symphonia` Playback

- **Unity instincts that mislead:** `AudioSource.Play()` on an
  `AudioClip` — decode is done, errors already surfaced at import.
  Here decode is streaming: header probe vs mid-stream corruption
  fail at different times (below), and the `OutputStream`/`Sink`
  handles have the same keep-alive lifetime trap as cpal's
  `Stream` (the lesson's `_stream` binding is shown but never
  explained — a Unity dev renaming it to `stream` and dropping it
  at scope end gets silence).
- **WRONG for current rodio (IMPRECISE at its own pin):** the
  commented 0.20 code (`OutputStream::try_default()`,
  `Sink::try_new(&handle)`, `Decoder::new(file)`) is *removed* by
  0.21 — `OutputStreamHandle` deleted, `Sink::try_new` →
  `Player::connect_new(stream.mixer())`, `try_default` →
  `OutputStreamBuilder::open_default_stream()`, `Decoder::new(BufReader)`
  → `Decoder::try_from(file)` — and 0.22 renames `Sink`→`Player`,
  `OutputStream`→`MixerDeviceSink`**[docs: rodio 0.23.0 UPGRADE.md]**.
  `cargo add rodio` today installs 0.23: every identifier in the
  snippet is unknown. The companion (0.23) pointedly uses only
  `Decoder::new(Cursor)` + `Source::total_duration()`, so playback
  wiring is compile-checked nowhere in the repo. (The mock-`main`
  inside the fence also calls `.unwrap()`s the real code would
  need `?` for — minor.)
- **IMPRECISE (Quick-check answer A):** "Decoder::new probes the
  header and errors there" is true for garbage bytes but overbroad
  as stated: a file with a valid header and truncated/corrupt
  payload passes construction and fails/shortens *during*
  iteration (playback) — the exact split a Unity dev must know
  ("import errors vs streaming errors"). **[compiled: fresh rodio
  0.23 probe — garbage → `Err` at construction; header-valid/
  truncated (declares 8000 samples, 1000 present) → `Ok` claiming
  1 s duration, iteration yields only 1000 samples.]** The
  symphonia-underneath claim is **OK**
  (default since 0.21, docs UPGRADE). Warns? **No** on version,
  **Partial** on the decode/playback split.

### 17.11 Choosing a Graphics Stack

- **Unity instincts that mislead:** Unity devs choose via enums/
  ScriptableObjects and engine feature tables, not string-match
  dispatch. The lesson *knows* this — its Quick check turns the
  brittleness into the lesson ("stringly-typed dispatch is brittle
  by design") — but then ships only the joke: no criteria beyond
  job name (team size? shipping target? 2D vs 3D ECS? packaging
  constraints?), and the table omits the combinations a Unity dev
  actually asks about (egui *inside* bevy for tools, macroquad vs
  bevy for "2D game that must ship", wgpu under bevy). The default
  arm silently absorbs every typo/case variant (**[compiled:
  `pick("game_ecs")` and `pick("GAME-ECS")` both return the
  default arm]**) — acknowledged in the Quick check, so partially
  self-aware.
- **OK:** the `SNIP:OK` fence compiles standalone **[compiled]**;
  "(7.14 vetting applies)" cross-ref is the right instinct.
  Warns? **Yes** (the heading's own Quick check is the warning).

### 17.12 Game-Loop Math (std-only)

- **Unity instincts that mislead — and this heading is aimed at
  them:** (a) `Vector3.Lerp` **clamps** `t` to [0,1]
  (`LerpUnclamped` extrapolates); the hand-rolled `lerp` here
  extrapolates freely **[compiled: `lerp(a,b,2.0)` = (20,40),
  `lerp(…,−0.5)` = (−5,−10)]** — a Unity dev porting smoothing
  code will overshoot exactly where Unity wouldn't. (b) Unity's
  `Time.fixedDeltaTime` accumulator is engine-owned and capped;
  here `fixed_step` is uncapped in the shipped function
  **[compiled: a 10 s hitch runs 600 steps]** — the spiral-of-death
  guard exists only as Try-it prose ("clamp `steps` per frame"),
  i.e. the shipped code teaches the bug the Try-it then asks to
  fix. (c) `Update`-dt intuition vs fixed-step: stated correctly.
- **OK (and admirably honest):** the f32 trap is real and verified
  **[compiled: `fixed_step(0.05, 1/60)` runs 2 steps; remainder
  0.016666664 (bits 3c888887) < step 0.016666668 (3c888889),
  Δ≈−3.7×10⁻⁹; the f64 accumulator runs the expected 3]**. The
  appendix twin's claims also check out: 0.02 s frame → 1 step,
  `pos=(10,5)`, α≈0.2 render≈(2,5) **[compiled]**; its Try-it
  (0.05 s → "two fixed steps") is *accidentally* right via the same
  f32 shortfall — pos=(19,9.5) after 2 steps. **[compiled]**
- **Structural defects:** the heading number 17.12 is used twice
  (main lesson and appendix deep example, same title, different
  `Vec2::lerp` signatures — instance method vs associated fn — a
  Unity dev grepping "17.12" lands on two different APIs); and the
  Quick check block is split by a stray fragment —
  "**Unit 18 — Systems, `no_std` & Embedded" (line 524) sits
  between the question (lines 520–522) and its `<details>` answer
  (line 526), with the `**Next:**` link above it. The question's
  answer literally begins mid-sentence after a page-footer
  fragment. Warns? **Yes** on the float trap (the heading's best
  moment); **No** on clamp-vs-extrapolate and the uncapped loop.

### U9 skim (pattern completeness, as briefed)

U9's catalogue (literals/bindings/wildcard; struct/tuple/slice
patterns incl. `[first, .., last]`; ranges/or/guards/`@`/reference
patterns with 2024 match ergonomics; `box` patterns removed in
1.100; blocks/closures/struct-update) is broad, and 17.x leans on
it correctly (`match` in `pick`, exhaustive `Msg` match in iced's
`update`). Gaps a 17.x learner hits within the week, none taught
in U9: (1) `if let` / `let`-`else` / `while let` — absent from U9
(grep: no matches), yet unavoidable in cpal device fallbacks,
macroquad texture loads and bevy `Query` single-entity access;
(2) enum variants carrying data in or-patterns/guards (a real
`Msg::Key(KeyCode)`), since 17.2's `Msg` is unit-only; (3) slice
patterns against `&[bool]` input state. One internal flaw spotted
in passing (outside U17 scope, flagged for the U9 owner): 9.5's
Idea already enumerates all six range types including
`RangeToInclusive`, yet its Quick check asks "which range form's
type is missing" and answers `RangeToInclusive` — the premise
contradicts the inventory on the same page.

---

## 2. Checkpoint upgrades

Format follows the house style: type (MCQ 4-option / Predict / Fix /
Write-3-lines), level **A** (recall/apply) or **B** (analyse/transfer),
★ = flagship trap. One item per main heading 17.1–17.12 (12 items,
rotating MCQ→Predict→Fix→Write-3). **§2.1 contains questions only;
the answer key is §2.2.**

### 2.1 Questions

**17.1-1 · MCQ · B ★★** — In egui, where do a window's dragged
position, a scroll area's offset and a text field's cursor survive
between frames?
A. Only in fields you declare on your `App` struct
B. In the widget tree egui retains for you, like Unity's Canvas
C. In egui `Context` memory keyed by widget `Id`, alongside your struct
D. Nowhere — widgets are rebuilt from scratch, so drag state resets each frame

**17.2-1 · Predict · B ★** — Iced model, `n = 0`, messages applied in
order: `Inc`, `Inc`, `Dec`, `Dec`, `Dec`. (a) What does `view` display?
(b) `view` is called twice with no message between — can the two
rendered strings differ? Why/why not, in one clause.

**17.3-1 · Fix · A ★** — Fresh Tauri 2 scaffold. Rust registers
`greet`; the page's button does
`window.__TAURI__.core.invoke('greet', { name: 'ada' })` and throws
`TypeError: Cannot read properties of undefined (reading 'core')`
before any "command not found". Give the one-line config fix *or*
the one-line import fix that makes the call reach Rust (name which
you'd ship for a bundled app, one clause).

**17.4-1 · Write-3 · B ★** — Write the 3 lines instance → adapter →
(device, queue) for **wgpu 31** with `pollster::block_on`, in a fn
returning `Result<_, Box<dyn Error>>`. (The lesson's
`request_device(&desc, None)` form is not accepted.)

**17.5-1 · MCQ · A ★** — You uncomment 17.5 verbatim and run it.
What happens on screen and in `integrate`?
A. A window opens and `integrate` runs every frame
B. Nothing: the `App` is dropped unused — no systems, plugins, entities or `.run()`
C. `integrate` runs once, then the program exits
D. A window opens; `integrate` panics on the empty query

**17.6-1 · Predict · B ★** — The 17.6 loop advances `x += 2.0` once
per frame. (a) Starting `x = 100.0`, at what `x` is the circle drawn
on the 3rd frame? (b) The same build at 120 fps vs 30 fps: how far
does the circle travel in one second in each case? (c) Name the
macroquad call that fixes (b) without an accumulator.

**17.7-1 · Fix · B ★★** — `opened.resize(2, 2, FilterType::Triangle)`
on a 4×2 image yields a 2×1 image, but the thumbnail *must* be
exactly 2×2. One-word fix, and state in one clause why the
Checkpoint's "thumbnail = aspect-preserved, resize = exact dims"
rule misled you.

**17.8-1 · Write-3 · A** — In 3 lines (resvg 0.51): parse SVG text
to a tree, build the `Transform` for a 100×100 pixmap **without
distorting** a non-square SVG, render into the pixmap. (`FitTo`
is not accepted.)

**17.9-1 · MCQ · B ★** — You build a cpal output stream correctly,
call `.play()`, store nothing (`let _ = stream;` dropped at the
semicolon), and hear silence. Why?
A. cpal needs `Stream::play()` on a *second*, kept handle
B. Dropping the `Stream` stops playback — the handle must live as long as the sound
C. The callback was `FnOnce`, so it fired zero times
D. `default_output_config` must be re-queried per buffer

**17.10-1 · Predict · B ★** — `rodio::Decoder::new(r)` where
(a) `r` is garbage bytes, (b) `r` is a valid WAV header declaring
8000 data bytes but the file ends after 1000. For each: does the
failure surface at `Decoder::new`, or later — and if later, where?

**17.11-1 · Fix · A** — `pick("game_ecs")` returns
`"std first; …"`. Using 17.11's own match arms, fix the *call*
(one changed line) so it returns `"bevy"`. Then name the design
change (one clause) that would make this class of bug a compile
error.

**17.12-1 · Write-3 · B ★★** — Write 3 lines that add a
spiral-of-death guard inside `fixed_step` (cap the accumulator
and/or the steps per frame, dropping excess time). Your guard must
keep the normal case intact: `fixed_step(&mut 0.0, 0.05, 1.0/60.0)`
still runs its usual number of steps.

### 2.2 Answer key

**17.1-1 — C.** egui is immediate-mode for *drawing*, but widget
state with an `Id` (window drag, scroll, text cursor) persists in
`Context` memory between frames — eframe 0.38 even gates persisting
it behind `persist_egui_memory` **[docs]**. ★★ A is the lesson's
Gotcha overclaim ("state lives in *your* struct, not in widgets") —
true for app state, false for widget state; B is the retained-tree
(UGUI) instinct the heading exists to break; D is the overcorrection.

**17.2-1 — (a) `"-1"`.** 0→1→2→1→0→−1; `view` formats `n`
**[compiled: std analog; companion source test asserts the
3-message prefix → 1]**. (b) No — `view(&self)` cannot mutate `n`, so repeated calls
with no intervening `update` render identically (the fresh `String`
allocates, but the *value* is pure) ★. This is precisely the
discipline MonoBehaviour lacks: in Unity two `OnGUI` passes can
disagree because anything may mutate between them.

**17.3-1 —** ship the import: `import { invoke } from
'@tauri-apps/api/core'` and call `invoke('greet', { name: 'ada' })`.
The config alternative is `"app": { "withGlobalTauri": true }` in
`tauri.conf.json`, which injects `window.__TAURI__` **[docs: Tauri v2
config reference]**. (Bundled apps should import — global injection
exposes the IPC surface to any script in the page; either way the
error is *missing injection*, not a missing command.) ★ The lesson's
snippet assumes the global exists by default; in Tauri 2 it doesn't.

**17.4-1 —**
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

**17.5-1 — B.** `App::new()` is built and discarded; no
`add_systems`, no plugins, no spawn, no `.run()` — the process just
prints its shape line. ★ Unity auto-runs every `MonoBehaviour` on
an active GameObject; Bevy runs *only* what you register, and this
snippet registers nothing. (Fix shape: `App::new().add_plugins(DefaultPlugins)
.add_systems(Startup, setup).add_systems(Update, integrate).run()`
with `setup` spawning `(Transform, Velocity)`.)

**17.6-1 — (a) 104.0** (draw-then-advance order: 100, 102, **104**)
**[compiled]**. (b) 30 fps → 60 px/s; 120 fps → 240 px/s
**[compiled analog]** — speed is bought in frames, not seconds ★.
(c) `get_frame_time()` (macroquad) as the per-frame dt:
`x += 120.0 * get_frame_time();` (or the 17.12 accumulator if the
motion must be fixed-step). This is `Time.deltaTime`'s exact
counterpart and the lesson's snippet never calls it.

**17.7-1 — `resize_exact`.** `resize` fits *within* the bounds
preserving aspect (4×2 → 2×1); `resize_exact` forces 2×2
**[compiled, image 0.25.10]**. ★★ The Checkpoint's pairing is
backwards: the aspect-preserving pair is `thumbnail`/`resize`
(they differ in filter/speed — pixel (0,0) red 20 vs 29 in my
probe), and exactness belongs to a third method the lesson
never names.

**17.8-1 —**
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

**17.9-1 — B.** cpal's `Stream` is RAII: the callback thread lives
as long as the handle; `let _ = stream;` drops it at the semicolon
and playback stops — keep it bound (`let _stream = …;`) for the
sound's lifetime **[docs: cpal UPGRADING — "dropping the stream
still halts immediately"; 0.18 also returns streams paused on every
backend, so `.play()` is required]**. ★ The Unity instinct ("AudioSource owns its
clip") is exactly wrong here, and 17.9 never warns. (Version
footnote for the marker: on cpal 0.18 `build_output_stream` takes
`StreamConfig` by value + `timeout: Option<Duration>` with a
`SizedSample` bound **[docs]**, not 0.15's `&config`.)

**17.10-1 — (a) at `Decoder::new`:** garbage fails the header probe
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

**17.11-1 —** `pick("game-ecs")` (hyphen; the underscore falls to
the default arm) **[compiled]**. Design fix: an `enum Job { … }`
(or consts) so a misspelled/underscore key is E0433/E0599 at
compile time instead of a silent default-arm string at runtime ★.

**17.12-1 —**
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

## 3. Bevy / macroquad honesty audit

What a Unity dev with 4 shipped games will discover, heading by
heading, versus what the lesson promises.

### Bevy (17.5) — promise: "ECS basics", a `Query` system over `Transform`+`Velocity`

Will discover, in order: (1) the snippet's `App` does nothing
(§1/17.5) — the first compile is a lie by omission; (2) a window
needs the `DefaultPlugins` group, not "window plugin", and in
0.15-era terms brings winit + render + asset plugins whose compile
time alone dwarfs everything else in Unit 17; (3) spawning happens
in `Startup` via `Commands`, and command effects are **deferred**
to the next sync point — an entity spawned and queried in the same
system is absent (DOTS ECB has the same shape, but the lesson
never bridges it); (4) `Transform` is a component with hierarchy
propagation (`Parent`/`Children`, `GlobalTransform` maintenance
as a scheduled system), not the Unity `Transform` you poke —
moving a parent moves children through the propagation schedule,
not instantly; (5) system ordering is nondeterministic unless
`.chain()`/`.after()`/sets are used, and conflicting queries
panic on ambiguity detection in debug — Unity's script-execution
order inspector has no counterpart here; (6) sprites/rendering
need `Sprite` (+ asset loading through the async `AssetServer`),
camera needs `Camera2d`, and bundle types were split/renamed
across 0.15→0.17 (`SpriteBundle` → `Sprite`, `Event`→`Message`
split), none of which a learner on latest bevy will find explained;
(7) `FixedUpdate` exists and is the correct home for the 17.12
accumulator — the two headings never meet.

**Exact additions needed in 17.5:** (a) replace the discarded-`App`
main with the 5-line builder
(`add_plugins(DefaultPlugins)`, `add_systems(Startup, setup)`,
`add_systems(Update, integrate)`, `.run()`); (b) a `setup` fn that
spawns `(Transform::from_xyz(0.,0.,0.), Velocity(…), Sprite)` plus
`Camera2d`; (c) one sentence each on deferred `Commands`, system
ordering/ambiguity, and `Update` vs `FixedUpdate`; (d) pin bevy to
a version and say the pin expires ("rename churn is normal;
check the migration guide per release"); (e) put bevy in a
companion (even `cargo check` only) or label the fence
"UNVERIFIED — no companion covers this" the way the SNIP comment
labels FRAG.

### macroquad (17.6) — promise: "fastest to 'something moves on screen'"

True — for exactly the shipped circle. Will discover: (1) movement
is frame-counted (no dt in the snippet; `get_frame_time()` is the
counterpart to `Time.deltaTime`, never shown); (2) coordinates are
screen-space y-down — the first sprite/texture appears upside-down
to a Unity eye trained on y-up world space, corrected by
`Camera2D` which is also never shown; (3) textures/fonts are
`await`ed loads (`load_texture`), text needs a loaded font for
anything beyond the default; (4) input (`is_key_down`/`is_mouse_button_pressed`)
and collision (hand-rolled AABB) are call-by-call, no physics
engine, no animation system — sprite sheets are manual UV math;
(5) audio exists at all only via feature-gated `macroquad::audio`;
(6) window size/title come from `Conf` in `#[macroquad::main(conf)]`,
not shown; (7) there is no editor, no prefab, no scene — which is
fine for a jam game and disqualifying for the "ship it like Unity"
implication a 4-year indie dev hears in "game loop".

**Exact additions needed in 17.6:** (a) one `get_frame_time()` line
in the snippet (`x += 120.0 * get_frame_time(); x %= 800.0`) with
the refresh-rate warning; (b) one sentence: origin top-left, y
down, `Camera2D` for world space; (c) a 3-line texture/font load
(`load_texture("a.png").await.unwrap()` + `draw_texture`); (d) a
scope sentence: shapes/textures/input yes; physics, animation,
scenes, editor — no, that's bevy/wgpu territory, choose per 17.11.

Cross-cutting honesty note: macroquad at least has a
compile-checked companion bin; bevy has **nothing** — not even
`cargo check`. For the two headings a game developer will actually
act on, the verification depth is inverse to the promise size.

---

## 4. Top-10 fix list (ranked by severity)

1. **17.4 wgpu is uncompilable as taught:** pin a version; fix
   `request_device(&desc, None)` → one-arg `(&desc)` for wgpu 31;
   delete/replace the `set_clear_color(…)` pseudocode and the
   "triangle adds bind group layout" claim; make the Quick-check
   answer stop citing a companion line that doesn't exist.
2. **17.7 teaches two false facts:** correct the Checkpoint
   (`resize` preserves aspect; `resize_exact` is exact; `thumbnail`
   is the fast-filter variant) and rewrite the AVIF Quick check
   around the real asymmetry (default features *encode* AVIF;
   *decode* needs `avif-decoder`) — both verified by probe.
3. **17.10 rodio snippet names deleted APIs:** `try_default`,
   `Sink::try_new`, `Decoder::new(BufReader)` were removed/
   renamed in rodio 0.21–0.22; teach the 0.23 builder/`Player`
   spellings or pin 0.20 in a companion that proves them, and fix
   the Quick-check to split header-probe vs mid-stream failure.
4. **17.3 Tauri frontend cannot run as printed:** Tauri 2 does not
   inject `window.__TAURI__` without `withGlobalTauri: true`
   (prefer the `@tauri-apps/api/core` import); replace
   "permissions in tauri.conf.json" with capabilities files; add
   the `tauri-build`/`build.rs` + `generate_context!` compile-time
   config requirement; mark the lesson UNVERIFIED (no companion).
5. **17.5 bevy snippet wires nothing:** replace `let _ = App::new()`
   with the builder (`DefaultPlugins` + `Startup` spawn +
   `Update` system + `run()`), add camera/sprite to the Try-it,
   and state deferred-`Commands`/ordering/`FixedUpdate` in one
   line each; "window plugin" alone opens no window.
6. **17.1 version fork + misquoted Quick check:** say at the
   snippet which eframe it targets (0.29 `update`+`CentralPanel`
   vs 0.38 required `ui()`), and fix the Quick check to quote the
   snippet it grades (the printed code already has `Ok(…)`).
7. **17.12 guard the shipped loop, name the Lerp semantics:** cap
   steps/accumulator *in* `fixed_step` (Try-it prose doesn't stop
   a 600-step hitch), state that this `lerp` extrapolates unlike
   Unity's clamped `Vector3.Lerp`, and de-duplicate the 17.12
   heading number between main lesson and appendix.
8. **17.9 cpal: teach Stream lifetime + 0.18 signatures:** one
   sentence ("dropping the `Stream` stops the callback — bind it
   `_stream`") and the by-value `StreamConfig`/`timeout`
   `build_output_stream` shape from 0.18; draw the
   `SupportedStreamConfig` vs `StreamConfig` distinction.
9. **17.2 iced view emits nothing:** add the button wiring
   (`on_press(Msg::Inc)` etc.) or downgrade the Try-it to "logic
   counter (buttons are Unit-17.2-exercise X)"; move "derive
   `Default`" and "pin 0.14" from trailing comments to the struct.
10. **Stale cross-references and structural debris:** remove the
    "appendix 17.8 still teaches `FitTo`" pointer (appendix
    trimmed to 17.12 only), repair the 17.12 Quick check split by
    the stray "**Unit 18" fragment (line 524) between question and
    answer, and correct 17.6's "draw calls per frame" wording +
    add the `get_frame_time()`/y-down notes.
