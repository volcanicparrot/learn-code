# Wave 3 — Gamer Review: Unit 17 (GUI, Graphics & Games), deep pass

**Persona:** 16, mods Minecraft/Unity games, speedruns roguelikes, C# from
modding tutorials, Python for bots. Learns by breaking games. Allergic to
anything that smells like school homework. Strong intuition, weak patience
for theory-first order.

**Read completely:** `rust/lessons/u17-gui-games.md` (micro-lessons 17.1–17.12
+ appendix deep examples 17.1–17.12), `rust/lessons/u12-projects-deep.md`
(§12.11 shape engine, §12.12–12.16), `rust/lessons/u9-operators-patterns.md`
(skim), `rust/lessons/u14-track-primers.md` (§14.10–14.11).
**Checked:** `companions/gui-audio-check/src/lib.rs` + `Cargo.toml`,
`companions/media/src/lib.rs` + `Cargo.toml`.

**Method:** every factual claim below is marked **[compiled]** (rustc 1.100.1,
edition 2024, probes in `%TEMP%\opencode\u17probes\`, outside the repo; cargo
probes with `PATH` prepended `F:\learn-code\.toolchain\mingw64\bin`, `CC=gcc`),
**[docs]** (docs.rs signature page for the exact pinned version), or
**[source-only]** (read in the file, not executed).

---

## 1. Fun-factor log

Verdicts are for the micro-lesson as written. The appendix twin is noted where
it differs — sometimes the appendix is the better lesson, sometimes it's worse,
and **never once does the unit say which one to believe**. That dual-track
whiplash is itself a bounce trigger (see §4 #3).

### 17.1 `egui` Immediate Mode — **BOUNCE**

- Exact quote: "**Try it:** counter app (button+label) — the hello-world of egui."
- Why I bounce: a counter button is homework with a window. I've already built
  mod menus. The code block is also commented out — `cargo add eframe` and my
  first real compile fails (see F1).
- Hook that fixes it: **"Build a Cheat-Engine-lite trainer panel."** Sliders
  (`ui.add(egui::Slider::new(&mut self.value, 0.0..=100.0))`, appendix L342)
  for boss HP / player speed; the struct fields are the game state, exactly
  like fields you poke in Cheat Engine. Bonus Unity translation: "this is
  BepInEx + IMGUI menu, but the button redraws every frame."

### 17.2 `iced` (Elm Architecture) — **BORDERLINE → BOUNCE on the snippet**

- Exact quote: "**Idea:** `iced` — Elm-style `State + Message -> update -> view`."
  Try-it: "**Inc/Dec counter + reset button.**"
- Why I bounce: the shipped `view` has *no buttons at all* — it only renders
  `text(format!("{}", self.n))`. The Try-it's Inc/Dec/reset buttons **cannot
  be pressed** because nothing emits `Msg::Inc`. Theory-first, broken demo.
- Hook that fixes it: frame `update` as **a roguelike run-state machine**:
  `Msg::LevelUp`, `Msg::PlayerDied`, `Msg::FloorCleared`; `update` is the
  game-logic tick, `view` is the HUD. Speedrunner translation: messages are
  splits on a timer — event in, state mutates, display redraws. Pure view =
  "your HUD never mutates health, it just reads it."

### 17.3 Tauri (Web Frontend + Rust Backend) — **BOUNCE**

- Exact quote: "**Try it:** one command + one button; measure bundle vs
  Electron baseline in README."
- Why I bounce: "measure … in README" is literally homework phrasing, and the
  demo is `greet(name)` — the `hello, {name}` every JS tutorial starts with.
  Nothing here is a *game/tool* artifact. Also: Tauri is verified **nowhere**
  in the companions (see inventory) — longest install, least proof.
- Hook that fixes it: **a Minecraft mod-manager shell.** Web UI = mod list
  (checkboxes, versions); Rust `#[tauri::command] fn install_mod(...)` does
  the file work; JS `invoke` is the button. That's a tool I'd actually ship,
  and it reuses my JS-brain instead of fighting it.

### 17.4 `wgpu` (Clear + Triangle) — **BOUNCE (hardest)**

- Exact quotes: "**Idea:** `wgpu` = WebGPU abstraction (Vulkan/DX12/Metal
  backends)." / "// Triangle adds: bind group layout + shader module +
  draw(3,..) — see wgpu examples repo."
- Why I bounce: the entire lesson is a comment telling me to go read another
  repo. "Minimal viable: clear colour frame, then/shader triangle" — the
  *then* is doing all the work. No Cargo.toml version pin at all, and the
  two calls it does show don't match current wgpu (F3).
- Hook that fixes it: lead with the appendix's own Try-it — **"clear with a
  colour that sines over time"** — reframed as a **boss-fight damage flash**:
  screen edges pulse red when the boss hits you. That's a game effect I can
  see and tweak in 10 seconds. Analogize: "wgpu is Vulkan with seatbelts;
  Unity's Vulkan renderer is doing this exact pipeline under your game."

### 17.5 `bevy` ECS Basics — **BOUNCE**

- Exact quote: "**Try it:** one entity + integrate system + `window` plugin;
  move it with V."
- Why I bounce: "move it with V" — V what? Press V? Velocity? The micro
  snippet is a `Velocity(f32)` struct and an `App::new()` that is immediately
  discarded, printing a string. No sprite, no window, no movement a human
  can see. And Bevy isn't in any companion — zero verification anywhere (F5
  inventory).
- Hook that fixes it: **100 slimes chasing the player.** `Velocity` +
  `Transform` components, one `Query<(&mut Transform, &Velocity),
  With<Enemy>>` system. Translate for a Unity modder: "components are just
  data stuck on an entity id — like the extra fields your BepInEx patch
  tacks onto a GameObject; systems are `Update()` methods, but they fetch
  *all* matching entities at once instead of being one-per-object."

### 17.6 `macroquad` 2D Loop — **HOOKED in spirit, BOUNCE in execution**

- Exact quote: "**Idea:** friendly 2D immediate drawing (shapes/text) over a
  game loop — fastest to “something moves on screen”."
- Why I *almost* stay: this is the first heading that promises motion. Why I
  bounce anyway: the micro code is commented out and prints
  `"macroquad shape — draw calls per frame"`. The appendix has the **real**
  loop — the unit just doesn't trust me with it up top. Also its Try-it
  points at the wrong unit (F4).
- Hook that fixes it: use the appendix loop as the micro lesson and call the
  circle a **bouncing loot goblin** / roguelike projectile. "This is
  `DontDestroyOnLoad` variables + `Update()` redraw — state lives in plain
  Rust variables across frames, exactly like your mod's static fields."

### 17.7 `image` Crate IO — **BORDERLINE**

- Exact quote: "**Try it:** thumbnail a photo; print dimensions before/after."
- Why I bounce: "thumbnail a photo" is a Flickr homework task. Why I *don't*
  fully bounce: this is one of only two headings with real, companion-verified
  code that runs **[compiled: media-copy tests pass]**.
- Hook that fixes it: **sprite-sheet factory for my mod.** Generate the 4×2
  gradient "texture," thumbnail it for the minimap, count the pure-red
  pixels to find the hitbox marker. Minecraft texture-pack translation:
  "this is what converts a 64×64 skin PNG — same file-in, smaller-file-out."

### 17.8 `resvg` / `tiny-skia` — **BOUNCE (no hands-on at all)**

- Exact quote: "**Checkpoint:** SVG string or bytes? *(parse to `usvg::Tree`
  first — resvg renders the tree, not raw text)*" — this heading has **no
  Try-it line at all** in the micro version.
- Why I bounce: parse → rasterize → PNG bytes is cool, but I'm given a
  checkpoint question instead of a thing to make. The appendix twin uses a
  dead API (F6), so even the hands-on path is booby-trapped.
- Hook that fixes it: **render my server's boss icon.** SVG in → 64×64 PNG
  out = the exact file a Minecraft server-list shows. "Vector logo in,
  pixel icon out, no browser involved" — I can ship that today.

### 17.9 `cpal` Audio Output — **BORDERLINE**

- Exact quotes: "`cpal` cross-platform audio IO: `Device` → `StreamConfig` →
  output stream with a data callback (sine wave = hello world)." Gotcha:
  "callback must never block/allocate — precompute, use atomics for control."
- Why I bounce: "sine wave = hello world" again. Why I stay half a second:
  the callback rule is *exactly* Unity's `OnAudioFilterRead` rule, which I
  already know from modding — the lesson just never says so. (Also both
  versions' code is wrong for their pins: F7.)
- Hook that fixes it: **8-bit roguelike bleeps.** 440 Hz = jump, 880 Hz =
  hit (appendix Try-it already has this!). "The callback is the audio
  thread: allocate/print in there and the game stutters — same reason your
  Unity mod must not `Debug.Log` per-sample."

### 17.10 `rodio` / `symphonia` Playback — **BOUNCE**

- Exact quote: "**Idea:** `rodio` plays decoders over cpal (`Sink`);
  `symphonia` is the pure-Rust decoder underneath many stacks."
  (No Try-it in the micro version; every audible line is commented out.)
- Why I bounce: a playback lesson where nothing plays and nothing is asked
  of me. The appendix at least opens `music.mp3`.
- Hook that fixes it: **boss music behind the fight** — `Sink` is Unity's
  `AudioSource.Play()`, `Decoder::new` sniffs the format like Unity does.
  And steal the companion's headless trick: decode a generated WAV and
  assert its duration (1.0 s for 8000 samples @ 8000 Hz) — testable with
  **no speakers**, which is how a speedrunner-tool author works anyway.

### 17.11 Choosing a Graphics Stack — **HOOKED-ish (only fully runnable stats lesson)**

- Exact quote: "**Idea:** decision table as code — match the job to the stack
  before reaching for crates (7.14 vetting applies)."
- Why I stay: it compiles and runs as-is **[compiled]**, and picking tools
  fast is a real modder skill. Why it's not a clean hook: the strings are
  office-y (`"tool-window"`, `"elm-app"`) and the appendix table contradicts
  the micro table (`"game-2d"` exists in one, not the other — F8/probe).
- Hook that fixes it: rename the jobs gamer-side: `"mod-menu"` → egui,
  `"tiny-2d-game"` → macroquad, `"ship-a-real-game"` → bevy,
  `"boss-fight-3d-hell"` → wgpu. "Picking a stack is picking a mod loader:
  match the job first, argue about ecosystems second."

### 17.12 Game-Loop Math (std-only) — **HOOKED (best heading in the unit, buried last)**

- Exact quote: "**Idea:** fixed-timestep accumulator + lerp — the frame math
  every game/render loop needs, no crates required to learn it."
- Why I stay: it runs **[compiled]**, the numbers are checkable, and
  fixed-step is *speedrun/TAS determinism* — same inputs, same physics, every
  replay. Lerp is camera smoothing (Unity `Lerp`/`SmoothDamp`), spiral of
  death is the lag-spike-into-wall tunnel every roguelike player has died to.
- Hook that fixes it: move it **first**, frame it as "the math your game
  engine does 60×/second whether you see it or not." The appendix version
  (prev/pos/render interpolation) is the real deal — promote it.

### Companion inventory (what actually exists)

| File | Exports / verifies | Does NOT |
|---|---|---|
| `companions/media/src/lib.rs` (image 0.25, resvg+usvg 0.51, tiny-skia 0.12) | `make_gradient_png`, `thumbnail_dims`, `count_red_pixels`, `svg_to_png_bytes`; tests pass **[compiled: copied outside repo, `cargo test` 2/2 ok]** | — |
| `companions/gui-audio-check/` (eframe 0.38.1, iced 0.14, wgpu 31, cpal 0.18.2, rodio 0.23, macroquad 0.4.16, pollster 1.0.3) | lib: `CounterApp`, iced `Model/Msg`, `request_adapter_name`, `output_device_names`, `wav_duration_secs` + `tiny_silence_wav`; **plus `src/bin/macroquad_demo.rs`** (17.6 loop, compile-checked only, micro modulo style) | **AS-IS IT DOES NOT COMPILE [compiled]: `error[E0277] &str: BootFn` at lib.rs:67 — `iced::application("counter", …)` passes a title where iced 0.14 wants a boot fn. Every "executed in tests" claim in its header is therefore unexecuted as pinned.** With a one-line fix in a *temp copy only* (`application(Model::new, …).title("counter")`), all 4 lib tests pass and `macroquad_demo` builds (never launched). **Tauri and Bevy are entirely absent.** GUI windows compile-checked, never launched. |

---

## 1.x Factual WRONG / IMPRECISE claims

Severity = "first time a gamer hits this." All version claims checked against
docs.rs for the *pinned* version or by compiling.

| # | Where | Claim | Verdict |
|---|---|---|---|
| F1 | 17.1 micro L28 (`eframe = "0.29"`), appendix L354 (`eframe = "0.31"`) | `Box::new(\|_\| Box::new(App { count: 0 }))` as the `run_native` app-creator | **WRONG for its own pin [docs].** eframe 0.29.1's documented example is `Box::new(\|cc\| Ok(Box::new(MyEguiApp::new(cc))))` — an `Ok(..)` wrapper is required. Companion (0.38) also writes `Ok(Box::new(...))`. First real compile fails. |
| F2 | 17.2 micro L51 (`iced = "0.13"`) | `iced::run("counter", Model::default, Model::update, Model::view)` (title, boot, update, view) | **WRONG for its own pin [docs].** iced 0.13.1 `run(title, update, view)` takes **3** args — no boot fn (State: Default). Appendix L395 gets it right; companion 0.14 uses `iced::application("counter", Model::update, Model::view).run()`. Micro+appendix+companion = three different APIs, no arbiter named. |
| F3 | 17.4 micro L90, appendix L436 | `adapter.request_device(&Default::default(), None)` — two arguments; **no wgpu version pinned anywhere in 17.4** | **WRONG for wgpu 31 [docs].** 31.0.1: `request_device(&self, desc: &DeviceDescriptor<'_>)` — one argument (the `None` trace arg is gone). Unpinned + stale = unfixable by the reader without leaving the unit. |
| F4 | 17.6 micro L142 Try-it | "(fixed dt from 16.10-style accumulation)" | **WRONG pointer [source].** §16.10 is "Vectorization by Hand" / SIMD (u16 L207, L633). Fixed-step accumulation is §17.12 of *this* unit. A gamer following the pointer lands in SIMD-land. |
| F5 | 17.7 appendix L554 Gotcha | "`DynamicImage` decodes lazily, but decoded pixels cost memory" | **WRONG wording [docs].** `image::open` (0.25.10) opens and decodes into a `DynamicImage` — pixels are materialized eagerly; there is no lazy decode handle to hold. (The memory moral is fine; the mechanism claim is backwards.) |
| F6 | 17.8 appendix L563/L571 vs micro L202–210 | Appendix pins resvg/usvg 0.39 + tiny-skia 0.8 and calls `resvg::render(&tree, usvg::FitTo::Zoom(1.0), None, &mut pixmap)`; micro says "resvg 0.51 dropped FitTo… (Earlier sketches pinned resvg 0.44 / FitTo — API moved; pin 0.51.)" | **STALE + self-contradicting [source+compiled].** 0.51 is what the companion compiles with **[compiled: media-copy test ok]**; the appendix's 0.39/FitTo path is dead, and even the micro's own history note misremembers the appendix pin (0.44 vs actual 0.39). Micro additionally never warns that `Transform::from_scale(w/size.width(), h/size.height())` **stretches non-uniformly** when aspect ratios differ — silent sprite distortion. |
| F7 | 17.9 micro L229 (`cpal = "0.15"`), appendix L589 (`cpal = "0.17"`) | Micro: `let _ = (StreamConfig::default, SampleFormat::F32);` Appendix: `cpal::default_output_device()` | **BOTH WRONG for their pins [docs].** cpal 0.15.3 `StreamConfig` implements Clone/Debug/Eq/From\<SupportedStreamConfig>/PartialEq — **no `Default`**. cpal 0.17.3 has no free `default_output_device` fn (host method only; companion 0.18 agrees). |
| F8 | 17.11 micro L264–276 vs appendix L646–657 | Micro `pick("game-2d") -> "macroquad"`; appendix `checklist(&["game-2d"])` | **IMPRECISE/contradictory [compiled].** Appendix table keys are full sentences (`"quick 2D prototype"` → macroquad, `"2D game, batteries included"` → bevy); `"game-2d"` matches nothing: probe prints `checklist_empty=[]`. Micro's tidy strings and appendix's sentence-keys are incompatible vocabularies for the same decision. |
| F9 | 17.5 appendix L502 Gotcha | "Bevy's scheduler **rejects** overlapping writes" | **IMPRECISE [source-only].** Overlapping `&mut` access in one schedule is a runtime scheduling/ambiguity matter (ordering needed for parallel execution), not a compile-time rejection the reader will ever see as written. Bevy is compiled nowhere in this repo, so the unit cannot be checked on it. |
| F10 | Whole unit version drift | eframe 0.29 / 0.31 / companion 0.38.1; iced 0.13 / 0.13 / 0.14; cpal 0.15 / 0.17 / 0.18.2; rodio 0.20 (shape) / 0.19 / 0.23; resvg 0.51 / 0.39 / 0.51 | **IMPRECISE by omission [source].** `LIBRARIES.md` §13–14 pins *no versions at all*. A gamer who `cargo add`s latest (the natural move) breaks every snippet in a different way, and the unit never says "the companion is the source of truth." |
| F11 | 17.12 appendix L726 Try-it | "replace `0.02` with `0.05` — **two** fixed steps execute" | **CORRECT in f32, unexplained [compiled].** Decimal math says 3 (0.05×60); f32 says 2 — probe: `steps=2, acc_after=0.016666664 < 1/60`. The lesson is right but never shows the residue, so it *looks* wrong to anyone who checks by hand. Needs the one-line f32 note (used as a ★ trap in §2). |
| F12 | 17.4 appendix L435–462 "shape" fence | `wgpu::Adapter::request_adapter(&...)`, `let surface = ...;`, `rpass.set_pipeline(&pipeline); // <- full pipeline code not shown` | **Not compilable as written [source].** Ellipses and an undefined `pipeline` inside a fenced rust block. As a *labelled shape* it's honest ("shape only" L434), but a gamer pasting it gets errors, not a triangle — and the Try-it sends them off-repo (L92). |
| F13 | `companions/gui-audio-check/src/lib.rs` L63–68 (the unit's own verification companion) | `iced::application("counter", Model::update, Model::view).run()` with comment "the title comes from the `application(...)` builder" | **WRONG — companion fails to compile as pinned [compiled].** cargo test on a straight copy: `error[E0277]: the trait bound &str: BootFn<_, _> is not satisfied` at lib.rs:67; iced 0.14 `application(boot, update, view)` — first arg is a **boot fn**, title is a `.title(...)` builder call. Consequence: the header's "cpal enumeration, rodio WAV decode and a wgpu adapter request DO execute in tests" never executed from the repo state. In a temp copy with the one-line fix (`application(Model::new, Model::update, Model::view).title("counter").run()`), all 4 tests pass: iced logic ok, `audio output devices (1) : ["Speakers/Headphones (Realtek(R) Audio)"]`, rodio duration ok, `wgpu adapter: Vulkan`. |

**Verified-correct highlights** (so fixes don't break them): 17.11 micro and
appendix print exactly what their checkpoints claim **[compiled]** —
`picks: ["wgpu", "bevy"]` in STACKS-declaration order, duplicate needs deduped
by table order (`dup_need=["wgpu"]`). 17.12 appendix assert `pos == (10.0, 5.0)`
after one 20 ms frame **[compiled]**. 17.7's "exactly 1 strongly-red pixel"
claim (red=120 at x=3,y=0) matches the companion formula and its passing test
**[compiled]**. Appendix 17.10's rodio 0.19 `OutputStream::try_default()`
exists in that pin **[docs]**.

---

## 2. Checkpoint upgrades

One item per main heading 17.1–17.12, rotating MCQ / Predict / Fix / Write-3
with A (core) / B (bridge) levels and ★ traps, in the house style of Units
9/12/14. **Questions first (§2.1), answer key separate (§2.2)** — no peeking
while playing.

### 2.1 Questions

**17.1 egui — MCQ · A**
Your egui counter does `if ui.button("click me").clicked() { self.count += 1; }`
and `ui.label(format!("count = {}", self.count))` every frame. Where does
`count` live between frames, and when is `clicked()` true?
A. egui stores the label text; `clicked()` stays true while the mouse is held.
B. In **your struct's field** — egui widgets are rebuilt every frame; `clicked()` is true for exactly one frame.
C. In the widget tree egui keeps in sync behind your back.
D. Nowhere — `count` resets to the `MyApp { count: 0 }` constructor value each frame.

**17.2 iced — Predict · B ★**
With the micro-lesson's `Model { n: 0 }` and `update` (`Inc => n += 1`,
`Dec => n -= 1`): messages arrive `Inc, Inc, Dec`. Give (a) exact `n` after
the third message, (b) what `view(&self)` shows, (c) whether `view` changed
anything — and name the trap in the micro snippet's own `view` (it renders
text only: what can never happen in that UI?).

**17.3 Tauri — Fix · A**
Your JS button runs `window.__TAURI__.core.invoke("add", {a: 2, b: 3})` (the
appendix Try-it), but every call fails with "command add not found". The Rust
side has `fn add(a: i32, b: i32) -> i32 { a + b }` written in `main.rs`. Give
the ≤3-line fix on the Rust side (no JS change allowed).

**17.4 wgpu — Write-3 · B**
In ≤3 lines, write the wgpu startup order (instance → adapter → device/queue)
as code-shaped lines, and add one clause naming the trap in the micro
snippet's `request_device(&Default::default(), None)` call (companion pins
wgpu 31 — check its signature shape before you write "None").

**17.5 bevy — MCQ · A ★**
`fn move_system(mut query: Query<&mut Position, With<Player>>)` runs over
three entities: (1) Player+Position, (2) Position only (a stray crate),
(3) Player only (a menu sprite). Which entities does the system touch?
A. All three — `Query` visits everything with a `Transform`-like struct.
B. (1) only — it needs **both** `Position` and the `Player` marker; (2) lacks the marker, (3) lacks the data.
C. (1) and (2) — `With<Player>` is just a naming hint.
D. None — `&mut Position` conflicts are a compile error.

**17.6 macroquad — Predict · B**
Appendix loop verbatim: start `x = 100.0`; each frame draws, then
`x += 2.0; if x > 800.0 { x = 0.0; }`. Exact drawn `x` on frames 1, 351, 352?
And under the *micro* variant `x = (x + 2.0) % 800.0` (same start), what is
drawn on frame 351 instead? (The two snippets in this unit disagree — say by
how much.)

**17.7 image — Fix · A ★**
A modder needs an exact 2×2 minimap thumb from the companion's 4×2 gradient
sprite and writes `img.thumbnail(2, 2)`. Saved result is 2×1, not 2×2.
(a) Why, in one clause? (b) Give the ≤3-line fix if a distorted-but-exact-2×2
thumb is acceptable, using `image::imageops::FilterType`. (c) Bonus trap:
would `img.resize(2, 2, FilterType::Triangle)` have fixed it? Why/why not?

**17.8 resvg — Write-3 · A**
In ≤3 lines, rewrite the appendix's dead call
`resvg::render(&tree, usvg::FitTo::Zoom(1.0), None, &mut pixmap)` for the
companion's resvg 0.51 API (width W, height H, tree size via `tree.size()`),
and state in one clause what silently happens to a 200×100 SVG rendered into
100×100 with independent x/y scales.

**17.9 cpal — MCQ · B ★**
Your sine callback fills `data: &mut [f32]` each call. Which callback body is
legal (no stutter, no crash)?
A. `println!("{sample}")` per sample so you can watch the wave.
B. Allocate a fresh `Vec` per buffer, fill it, then copy it into `data`.
C. Write one sample per channel into `data`, advancing a phase accumulator captured mutably; precompute everything else outside.
D. `thread::sleep(Duration::from_millis(10))` to pace the audio thread.

**17.10 rodio — Predict · A**
Using the companion helpers headlessly: `tiny_silence_wav(8000)` builds an
8-bit mono WAV at 8000 Hz. (a) Exact value (within 0.01) of
`wav_duration_secs(that_wav)`? (b) In the appendix playback shape, audio
keeps playing after `sink.append(source)` even if you immediately drop
`_stream` — true or false, and which handle must stay alive?

**17.11 stack picker — Fix · B**
A gamer pastes the appendix `checklist` and calls
`checklist(&["game-2d", "mod-menu"])` expecting `["macroquad", "egui + eframe"]`.
It returns `[]`. (a) Why? (b) One-line-per-need fix to the *call* (table
unchanged) returning exactly `["egui + eframe", "macroquad"]` **in that
order** — or state why order is impossible without editing the table.

**17.12 game-loop math — Predict · A ★**
Appendix math, fresh accumulator, target `(100, 50)`, lerp factor 0.1,
`DT = 1/60`, all `f32`. One frame arrives with `frame_dt = 0.05`. (a) How
many fixed steps run? (decimal-math answer vs actual answer — give both and
the leftover accumulator to 6 decimal places) (b) Exact `pos` after the
frame? (c) A 0.5 s hitch frame right after: how many steps, and what's the
spiral-of-death guard the Try-it asks for?

### 2.2 Answer key

**17.1 — B.** State lives in your own struct; the widget tree is rebuilt
every frame and `clicked()`/`changed()` are one-frame responses (appendix
17.1 Idea/Gotcha say exactly this). Trap A/D are the retained-mode mental
model imported from Unity's `OnGUI` habits. [source-only: the companion's
egui shape sits in the crate that currently fails E0277 (F13) — in the
patched temp copy the whole crate including `CounterApp` compiles.]

**17.2 — (a) `n == 1`; (b) view shows `"1"`; (c) view changed nothing
(`&self`, pure). Trap: the micro `view` emits no buttons, so `Msg::Inc`/
`Dec` can never be produced by clicking — the Try-it interaction is
impossible until `view` grows `button(...).on_press(Msg::Inc)` branches
(appendix 17.2 shows the real shape).** [compiled: std replica probe
`p_misc` printed `iced_model_after_Inc_Inc_Dec n=1`; the companion's
`iced_model_logic_runs` passes too — but only in a temp copy with the
one-line `run_iced` fix (F13); the repo companion as-is does not compile.]

**17.3 —** Register the command:
```text
#[tauri::command]
fn add(a: i32, b: i32) -> i32 { a + b }
// in invoke_handler: tauri::generate_handler![greet, add]
```
A Rust fn only becomes JS-callable when named in `generate_handler![...]`;
writing it in `main.rs` does nothing. [FRAG — Tauri is checked nowhere in
this repo; spelling follows the lesson's own appendix Try-it. Marked
uncompiled on purpose: a checkpoint must not claim a green build it never saw.]

**17.4 —** Model (order is the answer; signature trap is the grade):
```text
let instance = wgpu::Instance::default();
let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))?;
```
Trap: wgpu 31 `request_device` takes **only** `&DeviceDescriptor` — the
micro snippet's second `None` argument is stale (F3) [docs]. Micro also
never pins a wgpu version; the companion pins 31.0.1. [Adapter half
executed in the patched temp copy (`wgpu adapter: Vulkan` on this host);
device half executed nowhere; repo companion as-is blocked by F13.]

**17.5 — B.** `Query<&mut Position, With<Player>>` selects entities having
**both** components (appendix checkpoint, verbatim). Trap D: Bevy schedules
conflicting systems at runtime — it does not reject them at compile time
(F9). [FRAG — bevy 0.15 shape is compiled nowhere in this repo; answer is
the lesson's stated semantics.]

**17.6 — Appendix style: frame 1 draws `100`, frame 351 draws `800`,
frame 352 draws `0`. Micro modulo style (`x = (x + 2.0) % 800.0` after each
draw): frame 351 draws `0`.** Probe output **[compiled: `p_frames`]**:
appendix frames 1/350/351/352/353 draw `100/798/800/0/2`; micro-modulo
draws `100/798/0/2/4`. The two styles in this same unit disagree by one
frame at the wrap, because the appendix resets only *past* 800 (`x > 800`
after incrementing to 802) while modulo folds 800→0 immediately. If your
Predict said "both wrap on 351", you fell for the unit's own inconsistency
— that's the ★.

**17.7 — (a) `thumbnail` preserves aspect ratio (fits *within* 2×2), so
4×2 → 2×1. (b)**
```text
let thumb = img.resize_exact(2, 2, FilterType::Triangle);
thumb.save("thumb.png")?;
```
(distorts; acceptable for a minimap). **(c) No — `resize` also preserves
aspect (fit-within-bounds, just with a real filter instead of thumbnail's
fast one); `resize_exact` is the forcing variant.** Ground truth:
**[compiled: media-copy `cargo test` 2/2 ok + thumbprobe printed
`src=4x2 thumb=2x1 red=1`]**.

**17.8 —**
```text
let transform = tiny_skia::Transform::from_scale(width as f32 / size.width(), height as f32 / size.height());
resvg::render(&tree, transform, &mut pixmap.as_mut());
```
Trap clause: independent x/y scales **stretch** a 200×100 SVG into 100×100
(square-distorted) — no letterboxing; uniform fit needs `min(sx, sy)` on
both axes. `FitTo` was dropped in resvg 0.51 (micro L202 says so; appendix
still teaches it — F6). **[compiled: this exact code is the companion's
`svg_to_png_bytes`, test passes.]**

**17.9 — C.** Per-sample write + phase advance only; no printing,
allocating, or sleeping on the realtime audio thread (micro Gotcha:
"callback must never block/allocate"). This is Unity `OnAudioFilterRead`
discipline verbatim. [FRAG shapes; phase math replica **[compiled: `p_misc`]
** — 440 Hz @ 8000 Hz sr, amp 0.1: first samples `0.000000, 0.033874,
0.063742, 0.086074, 0.098229`. Note the micro snippet's
`StreamConfig::default` line itself doesn't compile (F7).]

**17.10 — (a) `1.0` s (8000 samples ÷ 8000 Hz; companion asserts
`|secs − 1.0| < 0.01`). (b) False as stated: dropping `_stream` ends
playback and invalidates handles (rodio 0.19 docs: "If this is dropped
playback will end"); the `OutputStream` must stay alive in a binding while
the `Sink` plays — that's why every example names it `_stream` instead of
dropping it.** [docs for (b) at the appendix pin; (a) **[compiled]** in the
patched temp copy (`rodio_decodes_wav_headless … ok`); repo companion as-is
blocked by F13.]

**17.11 — (a) The appendix table is keyed by full need-sentences**
(`"quick 2D prototype"`, `"desktop tool, immediate UI"`); `"game-2d"` and
`"mod-menu"` match no row, so `checklist` returns `[]` **[compiled: probe
`checklist_empty=[]`]**. **(b) Call with the table's own strings:**
```text
checklist(&["desktop tool, immediate UI", "quick 2D prototype"])
   // -> ["egui + eframe", "macroquad"]  (STACKS-declaration order)
```
Order note: results always come back in **table order**, not call order
(probe: `dup_need=["wgpu"]`, input order ignored) — so `["egui…",
"macroquad"]` happens to be table order here (row 1 before row 6); reverse
input order would *not* reverse output. Fix the vocabulary, not the fn.

**17.12 — (a) Decimal intuition: 3 steps. Actual f32: 2 steps**, leftover
accumulator `0.016666664` (< `DT` = 0.016666668, so the `while` stops)
**[compiled: `p1712micro` printed `steps=2 acc_after_0.05=0.016666664`;
`p1712appx` agrees]**. **(b) `pos = (19.0, 9.5)`** (two 10%-lerps toward
(100,50): (0,0)→(10,5)→(19,9.5)) **[compiled]**. **(c) A fresh 0.5 s frame:
29 steps** (f32 drift eats the 30th — probe `p1712appx`) — and the guard is
to **cap steps/accumulator per frame** (e.g. `accumulator.min(0.25)` or a
max-steps return) and log dropped time, exactly the lesson's Try-it; without
it, one hitch frame runs 29–30 physics steps and the next frame inherits the
debt — spiral of death. ★ The appendix's "two steps" Try-it (F11) is correct
*only because of this f32 residue*; the unit never shows it.

**Checkpoint item count: 12** (17.1 MCQ·A, 17.2 Predict·B★, 17.3 Fix·A,
17.4 Write-3·B, 17.5 MCQ·A★, 17.6 Predict·B, 17.7 Fix·A★, 17.8 Write-3·A,
17.9 MCQ·B★, 17.10 Predict·A, 17.11 Fix·B, 17.12 Predict·A★).

---

## 3. Project ladder — "tiny game/tool in 5 steps" (Unit 17 + companions only)

Rule: every step uses **only** Unit 17 material and the two companions. FRAG
steps say so honestly instead of faking a green build. Outputs marked
**[host]** vary by machine by design — everything else is exact.

### Step 1 — Approaching Slime (std-only, §17.12 verbatim logic)
Copy appendix 17.12's `Vec2::lerp` + accumulator loop; one 20 ms frame,
target `(100, 50)`. No window, no crates. This is your boss-approach/camera
smoothing brain, testable in a terminal.
Exact expected stdout **[compiled: `p1712appx`]**:
```text
render = (2.00, 1.00), accumulator left = 0.0033
```
and the lesson's own assert must pass: `pos == Vec2 { x: 10.0, y: 5.0 }`
(1 step, 10% of the way). Stretch (the ★): feed `0.05` and explain why steps
= 2, not 3 (see §2.2 17.12).

### Step 2 — Boss-Room Sprite Factory (`companions/media`)
Use the companion as a library: `make_gradient_png` (your 4×2 "texture"),
`thumbnail_dims(&path, 2)`, `count_red_pixels`, then `svg_to_png_bytes` on
an 8×8 red-rect SVG (boss icon). This is the Minecraft texture-pack /
server-icon pipeline.
Exact expected output **[compiled: media-copy `cargo test`]**:
```text
src=4x2 thumb=2x1 red=1
svg_png_magic=89 50 4E 47
```
(`red=1`: row y=0 reds are 0/40/80/120 with green=0 → only x=3 passes
red>100 ∧ green<50; row y=1 has green=100, filtered out. **[compiled:
thumbprobe example on the media copy printed `src=4x2 thumb=2x1 red=1` and
`svg_png_len=90 magic=89 50 4E 47`** — exact tuple, not just bounds.)

### Step 3 — Mod-Menu Brain, No Window (`companions/gui-audio-check`, headless parts)
Drive the companion's *logic* without launching windows: iced `Model`
updates, cpal device enumeration, rodio decode-duration, wgpu adapter
request. This is the part of a mod menu you can unit-test on a headless box.
Exact/pattern expected output:
```text
iced_after_Inc_Inc_Dec n=1
audio output devices (N) : [<names>]        <- [host] N/names vary
rodio_wav_duration=1.00
wgpu adapter: <Backend>                     <- [host] or "no adapter: ..."
```
`n=1` **[compiled: std replica + companion test in patched temp copy]**.
On this host the patched-copy run printed exactly:
`audio output devices (1) : ["Speakers/Headphones (Realtek(R) Audio)"]` and
`wgpu adapter: Vulkan` **[compiled]**; rodio duration asserted 1.0 s in-test
**[compiled]**. **Gate you must pass first:** the repo companion as-is fails
E0277 (F13) — fix `run_iced` (boot fn + `.title(..)`) before any of this runs.
Repo-edited? No: fix applied only in the temp probe copy, per report-only rules.

### Step 4 — Bouncing Loot Goblin (§17.6, FRAG window / compiled replica)
The windowed version is the appendix macroquad loop (`cargo add macroquad`
0.4). The companion ships `src/bin/macroquad_demo.rs` (micro modulo style,
"x = (x + 2.0) % 800.0") — it **builds** in the patched temp copy's
`cargo test` **[compiled]**, but launching needs a display and was **not**
verified; note the repo companion's lib failure (F13) blocks a plain
package-wide build until `run_iced` is fixed. The *logic* is verifiable
headlessly: simulate the increment/wrap arithmetic.
Exact expected replica output **[compiled: `p_frames`, `p_misc`]**:
```text
frame1 drawn_x=100
frame351 drawn_x=800
frame352 drawn_x=0
after_400_increments x=98 wraps=1
```
Gate: only claim "the goblin bounces" after the FRAG window run on a real
display; the replica proves the wrap math, including where micro (% 800)
and appendix (`> 800` reset) disagree by one frame.

### Step 5 — Trainer Panel Spec + Stack Pick (§17.1/17.4 shapes, §17.11 decision)
Assemble the tool you'd actually mod with: an egui trainer panel (FRAG —
companion `CounterApp` shape compiles only in the patched temp copy (F13),
never launched) whose sliders edit
boss HP/speed fields, a wgpu clear-colour "damage flash" (appendix Try-it),
and the §17.11 picker as your README's stack justification.
Exact expected picker output **[compiled: `p1711micro`]**:
```text
tool-window -> egui/eframe (immediate, fastest to UI)
raw-gpu -> wgpu (validation-first pipelines)
game-2d -> macroquad
```
Ship criteria (gamer-honest): Steps 1–3 fully green headlessly; Step 4
window + Step 5 panel marked "runs on my machine" with a screenshot — never
claimed from the compile-checked shapes alone.

---

## 4. Top-10 fix list (ranked by "loses the gamer" severity)

1. **7 of 12 micro snippets are commented-out shapes that only `println!` their own name** — a modder copies, runs, gets `"macroquad shape — draw calls per frame"`, and closes the tab. Ship the appendix's real loops up top (17.6 already has one) or label the micro honestly as pseudocode.
2. **Version pins are wrong for their own snippets** (eframe missing `Ok(..)`, iced 4-arg `run`, cpal `StreamConfig::default`, wgpu 2-arg `request_device`) — the first real compile fails 4 different ways before any game appears.
3. **Micro, appendix, and companion give three different APIs** (eframe 0.29/0.31/0.38, resvg 0.51 vs dead 0.39 `FitTo`, `"game-2d"` vs sentence-keys) with no designated source of truth — the gamer can't tell which layer to believe.
4. **No playable artifact anywhere in the unit** — counters, greet, and a sine beep instead of one boss-fight demo; 17.12's runnable math (the hook) is buried last.
5. **Tauri and Bevy — the two longest installs — are verified nowhere** (absent from companions entirely; bevy isn't even a dependency), so their lessons are pure trust-me text.
6. **17.4 sends the reader off-repo for the actual triangle** ("see wgpu examples repo") with ellipses and an undefined `pipeline` in the fence — paste = errors.
7. **Dangling pointer:** 17.6's Try-it cites "16.10-style accumulation" but §16.10 is SIMD vectorization; fixed-step lives in 17.12 of this same unit.
8. **The verification companion doesn't compile as pinned:** `gui-audio-check` fails with E0277 in `run_iced` (iced 0.14 `application()` wants a boot fn, not the title string), so its "executed in tests" header (cpal/rodio/wgpu) is unexecuted from the repo state — and the macroquad loop lives only in an unlaunched bin target.
9. **Checkpoints are definition flashcards** ("Immediate vs retained?", "What's a `StreamConfig`?") — school-recall framing for an audience that learns by predicting, breaking, and fixing; §2 above is the drop-in replacement set.
10. **Two silent-trust-breakers:** 17.7's "decodes lazily" gotcha is backwards (`image::open` decodes eagerly), and 17.8's independent x/y `from_scale` stretches sprites without warning — both punish the gamer for trusting the lesson.

---

## Appendix — probe log (all outside the repo)

Environment: rustc/cargo 1.100.1, edition 2024 for std probes; cargo probes
with `PATH` prepended `F:\learn-code\.toolchain\mingw64\bin`, `CC=gcc`
(per task spec). Probe dir: `%TEMP%\opencode\u17probes\`.

| Probe | What | Result |
|---|---|---|
| `p1711micro` | §17.11 micro `pick` verbatim | prints the 3 picker lines exactly as §1/§3 quote **[compiled]** |
| `p1711appx` | §17.11 appendix `STACKS`/`checklist` verbatim | 10-line table; `picks: ["wgpu", "bevy"]`; `checklist_empty=[]`; `dup_need=["wgpu"]` **[compiled]** |
| `p1712micro` | §17.12 micro `Vec2`/`fixed_step` verbatim + extensions | `mid=Vec2 { x: 5.0, y: 10.0 } steps=2` for 0.05 frame; `acc=0.016666664`; 0.02→1 step; successive-frame acc carries; lerp t=0/1/2 exact **[compiled]** |
| `p1712appx` | §17.12 appendix loop, frames 0.02/0.05/0.5 | 0.02→1 step, `pos=(10,5)`, render `(2.00, 1.00)`; 0.05→**2** steps `pos=(19,9.5)`; 0.5→29 steps **[compiled]** |
| `p_misc` | std replicas: iced Model logic, macroquad wrap, sine callback | `n=1`; appx-wrap after 400 increments `x=98 wraps=1` vs modulo `y=100`; sine440@8k first5 `0.000000,0.033874,0.063742,0.086074,0.098229` **[compiled]** |
| `p_frames` | §17.6 frame-by-frame drawn-x, both snippet styles | appx: f351=800, f352=0; micro-%: f351=0 — one-frame disagreement **[compiled]** |
| `media-copy` | `companions/media` copied outside repo, `cargo test` | 2/2 tests ok (gradient/thumbnail/red-pixel; SVG→PNG magic) **[compiled]** |
| `gui-copy` (as-is) | `companions/gui-audio-check` straight copy, `cargo test` | **FAILS: E0277 `&str: BootFn` at lib.rs:67** (iced 0.14 `application` first arg is boot, not title) **[compiled]** |
| `gui-copy` (patched temp only) | same copy + one-line fix `application(Model::new, …).title("counter").run()`, `cargo test` | 4/4 ok: iced logic; `audio output devices (1) : ["Speakers/Headphones (Realtek(R) Audio)"]`; rodio decode 1.0 s; `wgpu adapter: Vulkan`; `macroquad_demo` bin builds (not launched) **[compiled]** |
| `thumbprobe` | example in media-copy using companion API | `src=4x2 thumb=2x1 red=1`; `svg_png_len=90 magic=89 50 4E 47` **[compiled]** |
| docs.rs | eframe 0.29.1 `run_native`; iced 0.13.1 `run`; cpal 0.15.3 `StreamConfig`; cpal 0.17.3 index; wgpu 31.0.1 `request_device`; rodio 0.19.0 `OutputStream`; image 0.25.10 `open` | signatures as cited in F1–F3, F5, F7, §2.2 17.10 **[docs]** |

**Compiled-claims list (for the parent report):** p1711micro output; p1711appx
table+picks+empty-checklist; p1712micro steps/acc/lerp edges; p1712appx
0.02/0.05/0.5 frames; p_misc iced-n=1, macroquad wraps, sine first-5;
p_frames frame351/352 both styles; media-copy cargo test 2/2; thumbprobe
exact (2,1)/red=1/PNG-magic; gui-copy AS-IS E0277 failure; gui-copy patched
4/4 (iced logic, cpal 1×Realtek device, rodio 1.0 s decode, wgpu Vulkan
adapter, macroquad_demo builds unlaunched). Docs-only:
F1 eframe-Ok, F2 iced-3-args, F3 wgpu-1-arg, F7 cpal signatures, rodio-0.19
try_default/drop semantics.


