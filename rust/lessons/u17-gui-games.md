# Unit 17 — GUI, Graphics & Games (12 micro-lessons)

> **Before you start:** Units 1–12. FRAG = needs the named crate
> (`cargo add <crate>`); OK = std-only verified here.
> Atlas: [`LIBRARIES.md` §13–§14`](../LIBRARIES.md)
> **Text verification:** every visual outcome in this unit can be checked
> without sight — pipeline step logs, exact pixel/size numbers, button
> focus + activation by keyboard, and one spoken sentence per framework on
> its accessibility support. If a Try-it says "look at the window", the
> pass criterion is the logged numeric/text result stated next to it.

---

### 17.1 `egui` Immediate Mode

**Idea:** immediate-mode GUI (`eframe`/`egui`): every frame, you describe the UI again (`ui.button(..)`); no widget tree to keep in sync. Fastest path to a working window.

<!-- SNIP:FRAG — needs eframe -->
```rust
// Cargo.toml: eframe = "0.29" (0.38 in companions/gui-audio-check uses the newer `ui()` API — see companion)
// use eframe::egui;
// struct App { count: i32 }
// impl eframe::App for App {
//     fn update(&mut self, _ctx: &egui::Context, _f: &mut eframe::Frame) {
//         egui::CentralPanel::default().show(_ctx, |ui| {
//             if ui.button("click me").clicked() { self.count += 1; }
//             ui.label(format!("count = {}", self.count));
//         });
//     }
// }
// fn main() -> eframe::Result<()> {
//     let opts = eframe::NativeOptions::default();
//     eframe::run_native("demo", opts, Box::new(|_| Ok(Box::new(App { count: 0 }))))
// }
fn main() { println!("egui shape — immediate mode, rebuilt every frame"); }
```

**Try it:** counter app (button+label) — the hello-world of egui.
**Gotcha:** state lives in *your* struct, not in widgets — design state first.
**Checkpoint:** Immediate vs retained? *(describe-every-frame vs persistent widget tree)*


**Quick check** (try it before peeking):

The §17.1 snippet
    (`eframe::run_native("demo", opts, Box::new(|_| Box::new(App { count: 0 })))`
    at `eframe = "0.29"`) fails with E0308. The creator closure must return:
    A. `Box<App>`  B. `Box<dyn App>`  C. `Result<Box<dyn App>, Box<dyn Error>>`
    D. `App`

<details>
<summary>Answer</summary>

C. eframe's creator closure returns
    `Result<Box<dyn App>, Box<dyn Error>>`; compiling the lesson's 0.29
    snippet gives E0308 and rustc's own help text suggests wrapping in
    `Ok(...)`. ★ flagship trap: the "fastest path" snippet fails as
    printed.

</details>


**Screen-reader check** (linear format — answer aloud or in a typed file):

Given context, stated in words: an egui application uses the creator
closure form of the native runner. The closure currently ends with the
expression Box colon colon new applied to a closure whose body returns
Box colon colon new applied to the application value App with count 0.
The compiler refuses this with error E0308, because the creator
closure must return a Result holding a boxed trait object of the App
trait with an error type, not a bare boxed concrete application value.

Question: Fix the closure body by changing the returned expression so
it matches the required Result form, following the pattern of wrapping
the boxed application value in Ok. State the full corrected return
expression.

**Screen-reader answer:** Corrected return expression: Ok(Box::new(App { count: 0 }))
Reason: the creator closure must return a Result holding a boxed App
trait object. Wrapping the boxed value in Ok supplies the success
case of that Result and removes error E0308. If the compiler still
requires an explicit trait-object annotation in your version, annotate
the boxed value as a boxed dyn App trait object on the same line.

### 17.2 `iced` (Elm Architecture)

**Idea:** `iced` — Elm-style `State + Message -> update -> view`. Predictable data flow; pure `view(&self)`.

<!-- SNIP:FRAG — needs iced -->
```rust
// Cargo.toml: iced = "0.14" (0.13's 4-arg run() no longer exists)
// #[derive(Debug, Clone)]
// enum Msg { Inc, Dec }
// struct Model { n: i32 }
// impl Model {
//     fn update(&mut self, m: Msg) { match m { Msg::Inc => self.n += 1, Msg::Dec => self.n -= 1 } }
//     fn view(&self) -> iced::Element<'_, Msg> { iced::widget::text(format!("{}", self.n)).into() }
// }
// fn main() -> iced::Result { iced::application("counter", Model::update, Model::view).run() }
// (iced 0.14: run(update, view) via the application builder; derive Default for Model.)
fn main() { println!("iced shape — Elm loop: update + view"); }
```

**Try it:** Inc/Dec counter + reset button.
**Checkpoint:** Where does state change? *(only in `update` — view is pure)*


**Quick check** (try it before peeking):

Ignoring whether it compiles, run the §17.2
    logic by hand: `Model { n: 0 }`, apply `update(Inc)`, `update(Inc)`,
    `update(Dec)`. What does `view` display?

<details>
<summary>Answer</summary>

`"1"`. 0 → Inc → 1 → Inc → 2 → Dec → 1; `view` shows the
    count. (The companion's test asserts exactly this sequence.) The ★:
    the lesson's snippet cannot reach this code — at iced 0.13.1 it fails
    E0061/E0593/E0599 (compiled; see §1/17.2). Predicting the *logic* and
    knowing the *text* is broken are both the lesson now.

</details>


**Screen-reader check** (linear format — answer aloud or in a typed file):

Given context, stated in words: an Elm-style model holds an integer
field named n. A message enum named Msg has two cases, Inc and Dec.
An update method exists, taking self by mutable reference and one
message parameter named m. Inside that method is where state changes;
the view method never changes state.

Question: Inside the update method, write exactly 3 statements, in this
order. Statement 1: begin a match on m, followed by an open brace.
Statement 2: one match arm line for the Inc case, which adds 1 to self
field n, ending with a comma. Statement 3: one match arm line for the
Dec case, which subtracts 1 from self field n, ending with a comma
and the closing brace of the match on the same statement. In accepted
answers, the closing brace may stand on its own following line without
counting against the 3 statements; the 3 counted statements are the
match header and the two arms.

**Screen-reader answer:** Statement 1: match m {
Statement 2: Msg::Inc => self.n += 1,
Statement 3: Msg::Dec => self.n -= 1, }
Resulting behaviour: starting from n at 0, applying Inc, Inc, then Dec
leaves n at 1, and the pure view displays the text 1.

### 17.3 Tauri (Web Frontend + Rust Backend)

**Idea:** Tauri = static web frontend + Rust backend commands (`#[tauri::command]`), packaged as a desktop app. JS calls Rust via `invoke`.

<!-- SNIP:FRAG — needs tauri -->
```rust
// Cargo.toml: tauri = "2"
// #[tauri::command]
// fn greet(name: &str) -> String { format!("hello, {name}!") }
// fn main() {
//     tauri::Builder::default()
//         .invoke_handler(tauri::generate_handler![greet])
//         .run(tauri::generate_context!()).expect("tauri run");
// }
// frontend: const msg = await window.__TAURI__.core.invoke('greet', { name: 'ada' });
fn main() { println!("tauri shape — invoke bridges JS<->Rust"); }
```

**Try it:** one command + one button; measure bundle vs Electron baseline in README.
**Checkpoint:** Backend/frontend split? *(Rust commands + web UI; permissions in tauri.conf.json)*


**Quick check** (try it before peeking):

The Rust side registers
    `tauri::generate_handler![add]` and defines `fn add(...)`. The
    frontend button runs
    `window.__TAURI__.core.invoke('greet', { name: 'ada' })` and throws
    "command greet not found." Fix it with one changed line.

<details>
<summary>Answer</summary>

** register what the frontend calls:
    `.invoke_handler(tauri::generate_handler![greet])` (and define
    `greet`). One line, as asked.

</details>


**Screen-reader check** (linear format — answer aloud or in a typed file):

Question: In a Tauri application, how does the JavaScript frontend ask
the Rust backend to run a command function?

Option A: The frontend writes Rust code directly in the page, and the
build merges it into the backend at compile time.
Option B: The frontend calls invoke with the command name as a string
and an arguments object. The Rust side must register a function with
exactly that name in the invoke handler, and the command function
carries the tauri command attribute.
Option C: The frontend sends an ordinary HTTP request to localhost,
and a built-in web server routes it to any Rust function.
Option D: The frontend and backend share one memory space, so the
frontend notation calls the Rust function through a shared variable.

**Screen-reader answer:** Correct option: Option B, the frontend calls invoke with the command
name and an arguments object, and the Rust side registers a function
with exactly that name in the invoke handler, with the tauri command
attribute on the function. Reason: registration by name is the bridge.
A name mismatch between the frontend call and the handler registration
produces a command-not-found error at run time.

### 17.4 `wgpu` (Clear + Triangle)

**Idea:** `wgpu` = WebGPU abstraction (Vulkan/DX12/Metal backends).
Pipeline: instance → adapter → device/queue → surface → render pass.
Minimal viable: clear colour frame, then/shader triangle.

<!-- SNIP:FRAG — needs wgpu + winit -->
```rust
// Key calls (wiring abbreviated):
// let instance = wgpu::Instance::default();
// let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
// let (device, queue) = pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();
// // surface configure → frame → encoder.begin_render_pass(...).set_clear_color(...) → submit
// Triangle adds: bind group layout + shader module + draw(3,..) — see wgpu examples repo.
fn main() { println!("wgpu shape — see comment for the call chain"); }
```

**Try it:** clear-to-colour first (no geometry); then the tutorial triangle.
**Gotcha:** validation errors are your debugger — enable `validation` feature early.
**Checkpoint:** wgpu vs egui (17.1)? *(raw GPU API vs batteries-included immediate GUI)*


**Quick check** (try it before peeking):

Write the three `pollster::block_on` lines
    that go instance → adapter → (device, queue), in the form the
    `gui-audio-check` companion uses.

<details>
<summary>Answer</summary>


    ```text
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default(), None))?;
    ```
    (Shape taken from the repo's own `gui-audio-check` companion, which
    executes the adapter request; `request_adapter` returns `Result` in
    current wgpu.)

</details>


**Screen-reader check** (linear format — answer aloud or in a typed file):

Given context, stated in words: a wgpu program runs these steps in
order. Step 1: create the instance. Step 2: request the adapter, in a
blocking call, and unwrap the result. Step 3: request the device and
the queue together, in a blocking call, and unwrap the result. Step 4:
configure the surface. Step 5: begin a render pass on an encoder and
set its clear colour. Step 6: has not happened yet. The encoder has not
been submitted, and no frame has been presented to the surface.

Question: At this point in the program, what is visible on the window,
and what single next action makes the cleared frame appear?

**Screen-reader answer:** Visible result at this point: nothing new. The window still shows
whatever it showed before, because the encoded clear has not been
submitted to the queue and no frame has been presented. Next action:
submit the encoder to the queue, then present the frame. Only after
submission and presentation does the cleared colour become visible,
and the program can log each step name and the frame count as its
text verification.

### 17.5 `bevy` ECS Basics

**Idea:** Entity-Component-System: entities are ids, components are
data structs, systems are fns over `Query`. `App` builder wires startup+
Update schedule.

<!-- SNIP:FRAG — needs bevy -->
```rust
// Cargo.toml: bevy = "0.15"
use bevy::prelude::*;
#[derive(Component)] struct Velocity(f32);
fn integrate(mut q: Query<(&mut Transform, &Velocity)>, time: Res<Time>) {
    for (mut t, v) in &mut q { t.translation.x += v.0 * time.delta_secs(); }
}
fn main() { let _ = App::new(); println!("bevy shape — systems over Queries"); }
```

**Try it:** one entity + integrate system + `window` plugin; move it with V.
**Checkpoint:** ECS vs OOP inheritance? *(data + free fns over inheritance trees)*


**Quick check** (try it before peeking):

A system takes
    `Query<(&mut Transform, &Velocity)>`. For an entity's row to appear
    in the iteration, the entity must have:
    A. `Transform` only  B. `&Velocity` only  C. both `Transform` and
    `Velocity`  D. either one

<details>
<summary>Answer</summary>

C. A `Query` row requires *all* listed components present.
    (`With<Player>`-style filters in the appendix narrow further; the
    base rule is conjunction.)

</details>

### 17.6 `macroquad` 2D Loop

**Idea:** friendly 2D immediate drawing (shapes/text) over a game loop —
fastest to “something moves on screen”.

<!-- SNIP:FRAG — needs macroquad -->
```rust
// Cargo.toml: macroquad = "0.4"
// #[macroquad::main("demo")]
// async fn main() {
//     let mut x = 100.0;
//     loop {
//         clear_background(macroquad::color::DARKGRAY);
//         draw_circle(x, 100.0, 20.0, macroquad::color::YELLOW);
//         draw_text("moving!", 20.0, 40.0, 24.0, macroquad::color::WHITE);
//         next_frame().await;
//         x = (x + 2.0) % 800.0;
//     }
// }
fn main() { println!("macroquad shape — draw calls per frame"); }
```

**Try it:** bouncing ball with velocity + wall bounce (fixed dt from 16.10-style accumulation).
**Checkpoint:** Retained scene graph? *(No — redraw everything each frame)*


**Quick check** (try it before peeking):

In §17.6's loop the circle is drawn at `x`,
    then `next_frame().await`, then `x = (x + 2.0) % 800.0`. Starting
    `x = 100.0`, at what `x` is the circle drawn on the third frame?

<details>
<summary>Answer</summary>

`104.0`. Frame 1 draws 100, then x→102; frame 2 draws
    102, x→104; frame 3 draws **104**. (Reading the loop order; the
    off-by-one is the point.)

</details>

### 17.7 `image` Crate IO

**Idea:** `image` decode/encode (png/jpeg/gif/webp…), resize/filter,
save. `DynamicImage` is the canvas type.

<!-- SNIP:FRAG — companion-verified: companions/media (image 0.25.10); needs its crate, see companions/ -->
```rust
// Cargo.toml: image = "0.25" (default features include png/jpeg/gif/webp)
use image::{GenericImageView as _, ImageBuffer, Rgba};

/// Create a 4x2 RGBA gradient and save it as PNG (encode path).
pub fn make_gradient_png(path: &std::path::Path)
    -> Result<(), Box<dyn std::error::Error>>
{
    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(4, 2);
    for (x, y, px) in img.enumerate_pixels_mut() {
        *px = Rgba([((x * 40) as u8).min(255), ((y * 100) as u8).min(255), 128, 255]);
    }
    img.save(path)?;
    Ok(())
}

/// Decode, report dimensions, thumbnail (aspect-preserved fit).
pub fn thumbnail_dims(path: &std::path::Path, max: u32)
    -> Result<(u32, u32, u32, u32), Box<dyn std::error::Error>>
{
    let img = image::open(path)?;
    let (w, h) = img.dimensions();
    let thumb = img.thumbnail(max, max);
    let (tw, th) = thumb.dimensions();
    Ok((w, h, tw, th))
}
// Verified by test: 4x2 PNG round-trips; thumbnail(2,2) -> (2,1);
// exactly 1 strongly-red pixel (red=120 at x=3,y=0).
```

**Try it:** thumbnail a photo; print dimensions before/after.
**Gotcha:** formats need features (`png`, `jpeg`…) — missing feature = runtime “format not supported”.
**Checkpoint:** `thumbnail` vs `resize`? *(aspect-preserved fit vs exact dims)*


**Quick check** (try it before peeking):

`img.save("thumb.avif")` returns an
    unsupported-format error. Fix it (either the filename or one
    Cargo.toml line) so the save succeeds.

<details>
<summary>Answer</summary>

** save as `"thumb.png"`, or add the feature:
    `image = { version = "0.25", features = ["avif"] }`. AVIF is not in
    image 0.25's default feature set; PNG is.

</details>

### 17.8 `resvg` / `tiny-skia`

**Idea:** `resvg` parses SVG → `tiny-skia` rasterizes to a `Pixmap`
(pixels you own). Render-to-image without a browser.

<!-- SNIP:FRAG — companion-verified: companions/media (resvg 0.51, usvg 0.51, tiny-skia 0.12); needs its crates, see companions/ -->
```rust
// Cargo.toml: resvg = "0.51", usvg = "0.51", tiny-skia = "0.12"
/// Parse SVG text to a `usvg::Tree`, rasterize into a `tiny_skia::Pixmap`,
/// return PNG bytes. Raw text is never rendered directly.
pub fn svg_to_png_bytes(svg: &str, width: u32, height: u32)
    -> Result<Vec<u8>, Box<dyn std::error::Error>>
{
    let tree = usvg::Tree::from_str(
        svg, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .ok_or("pixmap size must be non-zero")?;
    // resvg 0.51 dropped FitTo: scaling lives in the Transform now.
    let size = tree.size();
    let transform = tiny_skia::Transform::from_scale(
        width as f32 / size.width(), height as f32 / size.height());
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap.encode_png()?)
}
// Verified by test: 8x8 red-rect SVG -> PNG magic bytes present.
// (Earlier sketches pinned resvg 0.44 / FitTo — API moved; pin 0.51.)
```

**Checkpoint:** SVG string or bytes? *(parse to `usvg::Tree` first — resvg renders the tree, not raw text)*


**Quick check** (try it before peeking):

In three lines, using the resvg 0.51 API
    (§17.8 main): parse SVG text to a tree, build the scale transform for
    a 100×100 pixmap, render into the pixmap.

<details>
<summary>Answer</summary>


    ```text
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let tf = tiny_skia::Transform::from_scale(100.0 / tree.size().width(), 100.0 / tree.size().height());
    resvg::render(&tree, tf, &mut pixmap.as_mut());
    ```
    ★ `FitTo` is the stale-API trap: it was removed in resvg 0.51
    (appendix 17.8 still teaches it — see §3).

</details>

### 17.9 `cpal` Audio Output

**Idea:** `cpal` cross-platform audio IO: `Device` → `StreamConfig` →
output stream with a data callback (sine wave = hello world).

<!-- SNIP:FRAG — needs cpal -->
```rust
// Cargo.toml: cpal = "0.15"
use cpal::{traits::{DeviceTrait, HostTrait, StreamTrait}, SampleFormat, StreamConfig};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();
    let device = host.default_output_device().ok_or("no output device")?;
    let config = device.default_output_config()?;
    println!("rate={} ch={} fmt={:?}", config.sample_rate().0, config.channels(), config.sample_format());
    let _ = (StreamConfig::default, SampleFormat::F32);
    Ok(())
}
```

**Try it:** sine callback (phase accumulator per sample); stop on Enter.
**Gotcha:** callback must never block/allocate — precompute, use atomics for control.
**Checkpoint:** What's a `StreamConfig`? *(sample rate + channels + format contract)*


**Quick check** (try it before peeking):

Why must a cpal output callback never allocate,
    lock, or print?
    A. the compiler forbids it  B. it runs on the real-time audio thread;
    blocking/allocation can glitch or deadlock the stream  C. cpal
    panics on any allocation  D. callbacks are `FnOnce`

<details>
<summary>Answer</summary>

B. The callback runs on the real-time audio thread;
    blocking or allocating there glitches the stream or deadlocks
    against the very lock you took.

</details>

### 17.10 `rodio` / `symphonia` Playback

**Idea:** `rodio` plays decoders over cpal (`Sink`); `symphonia` is the
pure-Rust decoder underneath many stacks. Playback vs decode split.

<!-- SNIP:FRAG — needs rodio -->
```rust
// Cargo.toml: rodio = "0.20"
fn main() {
    // let (_stream, handle) = rodio::OutputStream::try_default().unwrap();
    // let sink = rodio::Sink::try_new(&handle).unwrap();
    // let file = std::fs::File::open("song.ogg").unwrap();
    // sink.append(rodio::Decoder::new(file).unwrap());
    // sink.sleep_until_end();
    println!("rodio shape — Decoder -> Sink -> cpal");
}
```

**Checkpoint:** Decode vs playback crates? *(symphonia decodes; rodio/cpal play)*


**Quick check** (try it before peeking):

`let src = rodio::Decoder::new(file).unwrap();`
    where `song.ogg` is corrupt. The failure surfaces:
    A. at `Decoder::new`  B. at `sink.append`  C. at `sleep_until_end`,
    after partial playback  D. never — rodio plays silence

<details>
<summary>Answer</summary>

A. `Decoder::new` probes the header and errors there;
    `append`/`sleep_until_end` are never reached.

</details>

### 17.11 Choosing a Graphics Stack

**Idea:** decision table as code — match the job to the stack before reaching for crates (7.14 vetting applies).

<!-- SNIP:OK -->
```rust
fn pick(job: &str) -> &'static str {
    match job {
        "tool-window" => "egui/eframe (immediate, fastest to UI)",
        "elm-app" => "iced (predictable state)",
        "web-desktop" => "tauri (web frontend + Rust commands)",
        "raw-gpu" => "wgpu (validation-first pipelines)",
        "game-ecs" => "bevy",
        "game-2d" => "macroquad",
        "images" => "image + resvg/tiny-skia",
        "audio" => "cpal (out) / rodio (play) / symphonia (decode)",
        _ => "std first; add the narrowest crate that fits",
    }
}
fn main() { for j in ["tool-window", "raw-gpu", "game-2d"] { println!("{j} -> {}", pick(j)); } }
```

**Checkpoint:** Window tool GUI in an afternoon → ? *(egui)*


**Quick check** (try it before peeking):

`pick("game_ecs")` returns the default arm
    `"std first; …"`. Using §17.11's own match arms, fix the *call* (one
    changed line) so it returns `"bevy"`.

<details>
<summary>Answer</summary>

** `pick("game-ecs")`. The arm key is `"game-ecs"` (hyphen);
    underscore input falls to the default arm — stringly-typed dispatch
    is brittle by design, which is the lesson inside the lesson.

</details>

### 17.12 Game-Loop Math (std-only)

**Idea:** fixed-timestep accumulator + lerp — the frame math every game/render loop needs, no crates required to learn it.

<!-- SNIP:OK -->
```rust
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vec2 { x: f32, y: f32 }
impl Vec2 {
    fn add(self, o: Vec2) -> Vec2 { Vec2 { x: self.x + o.x, y: self.y + o.y } }
    fn scale(self, s: f32) -> Vec2 { Vec2 { x: self.x * s, y: self.y * s } }
    fn lerp(self, other: Vec2, t: f32) -> Vec2 { self.add(other.add(self.scale(-1.0)).scale(t)) }
}
fn fixed_step(acc: &mut f32, frame_dt: f32, step: f32) -> u32 {
    *acc += frame_dt;
    let mut steps = 0;
    while *acc >= step { *acc -= step; steps += 1; }
    steps
}
fn main() {
    let a = Vec2 { x: 0.0, y: 0.0 };
    let b = Vec2 { x: 10.0, y: 20.0 };
    let mut acc = 0.0f32;
    println!("mid={:?} steps={}", a.lerp(b, 0.5), fixed_step(&mut acc, 0.05, 1.0 / 60.0));
}
```

**Try it:** spiral-of-death guard: clamp `steps` per frame; log dropped time.
**Checkpoint:** Why fixed step? *(deterministic physics; rendering interpolates with leftover acc)* Note the f32 trap in this very example: a 0.05 s frame against a 1/60 step runs **2** steps, not 3 — the f32 remainder 0.016666664 falls just short of step 0.016666668 (verified). Fixed-step code in f32 needs an epsilon or f64 accumulator.

---

**Next:** [Unit 18 — Systems, no_std & Embedded Deep](u18-systems-embedded.md) ·
Atlas: [`../LIBRARIES.md` §13–§14`](../LIBRARIES.md)
---

**Quick check** (try it before peeking):

`fixed_step(&mut acc, 0.05, 1.0 / 60.0)`
    with `acc = 0.0`: how many steps does the `while` loop run?
    (*Rotation bent here: this float trap is the heading's real lesson.*)

<details>
<summary>Answer</summary>

2 steps. (Compiled and ran the lesson's `fixed_step`:
    `steps = 2`, accumulator left 0.016666664.) 0.05 s is three 60 Hz
    ticks on paper; in f32, `1.0/60.0` rounds up just enough that after
    two subtractions the remainder (0.016666664) is less than the step
    (0.016666668) by ~4×10⁻⁹ and the loop stops. ★★ If your paper answer
    was 3, you understood the algorithm and met the float — the lesson
    should have warned you which one it was testing.

</details>


---

## Appendix — Executed Deep Examples (kept)

> Kept after Wave-2 audit (2026-12-25): the other eleven appendix drafts were deleted — they pinned superseded/absent APIs (incl. the removed resvg `FitTo` and a pseudocode wgpu fence). This one is std-only and executed-verified.

### 17.12 game-loop math — fixed timestep + lerp

**Idea:** a fixed timestep: accumulate frame time, step simulation by `DT` whole ticks, keep the remainder; interpolate between states for render with a hand-rolled `Vec2` (no nalgebra) — subtract, scale, add.

<!-- SNIP:OK -->
```rust
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vec2 { x: f32, y: f32 }

impl Vec2 {
    fn zero() -> Self { Self { x: 0.0, y: 0.0 } }
    fn lerp(a: Vec2, b: Vec2, t: f32) -> Vec2 {
        Self {
            x: a.x + (b.x - a.x) * t,
            y: a.y + (b.y - a.y) * t,
        }
    }
}

const DT: f32 = 1.0 / 60.0;

fn main() {
    let mut pos = Vec2::zero();
    let mut prev = Vec2::zero();
    let target = Vec2 { x: 100.0, y: 50.0 };
    let mut accumulator = 0.0;

    // one frame arrives (~20 ms)
    accumulator += 0.02;
    while accumulator >= DT {
        prev = pos;
        pos = Vec2::lerp(pos, target, 0.1);
        accumulator -= DT;
    }

    // render alpha: blend between prev and pos for sub-tick smoothness
    let alpha = accumulator / DT;
    let render = Vec2::lerp(prev, pos, alpha);
    println!("render = ({:.2}, {:.2}), accumulator left = {:.4}", render.x, render.y, accumulator);
    assert_eq!(pos, Vec2 { x: 10.0, y: 5.0 });
}
```

**Try it:** replace `0.02` with `0.05` — two fixed steps execute and `pos` creeps closer to `(100, 50)`.
**Gotcha:** never let `accumulator` grow unbounded — spiral of death: cap it (e.g. `accumulator.min(0.25)`) so a hiccup doesn't tunnel forever.
**Checkpoint:** After one 20 ms frame, how many simulation steps ran and what is `pos`? *(Answers: one step; `pos = (10.0, 5.0)` — 10% of the way from `(0,0)` to `(100,50)`.)*

---

**Back to:** [`../LESSONS.md`](../LESSONS.md) (index) ·
[`../LIBRARIES.md`](../LIBRARIES.md) §13 GUI/graphics/games · §14 audio/video ·
**Next:** [Unit 18 — Systems & Embedded](u18-systems-embedded.md) ·
fixes: [`../STACKOVERFLOW.md`](../STACKOVERFLOW.md)
