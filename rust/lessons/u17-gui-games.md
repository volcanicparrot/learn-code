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

**Do it now (60 seconds, before scrolling):** counter app (button+label) — the hello-world of egui.
**Gotcha:** state lives in *your* struct, not in widgets — design state first.
**Checkpoint:** Immediate vs retained? *(describe-every-frame vs persistent widget tree)*



**Quick check** (try it before peeking):

· MCQ · B ★★** — In egui, where do a window's dragged
position, a scroll area's offset and a text field's cursor survive
between frames?
A. Only in fields you declare on your `App` struct
B. In the widget tree egui retains for you, like Unity's Canvas
C. In egui `Context` memory keyed by widget `Id`, alongside your struct
D. Nowhere — widgets are rebuilt from scratch, so drag state resets each frame

<details>
<summary>Answer</summary>

— C.** egui is immediate-mode for *drawing*, but widget
state with an `Id` (window drag, scroll, text cursor) persists in
`Context` memory between frames — eframe 0.38 even gates persisting
it behind `persist_egui_memory` **[docs]**. ★★ A is the lesson's
Gotcha overclaim ("state lives in *your* struct, not in widgets") —
true for app state, false for widget state; B is the retained-tree
(UGUI) instinct the heading exists to break; D is the overcorrection.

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
// #[derive(Default)] struct Model { n: i32 }
// impl Model {
//     fn update(&mut self, m: Msg) { match m { Msg::Inc => self.n += 1, Msg::Dec => self.n -= 1 } }
//     fn view(&self) -> iced::Element<'_, Msg> {
//         iced::widget::column![
//             iced::widget::text(format!("{}", self.n)),
//             iced::widget::button("inc").on_press(Msg::Inc),
//             iced::widget::button("dec").on_press(Msg::Dec),
//         ].into()
//     }
// }
// fn main() -> iced::Result {
//     iced::application(Model::new, Model::update, Model::view).title("counter").run()
// }
// (iced 0.14: application(boot, update, view) + .title(..) — boot is a fn, NOT a title string.)
fn main() { println!("iced shape — Elm loop: update + view"); }
```

**Do it now (60 seconds, before scrolling):** Inc/Dec counter + reset button.
**Checkpoint:** Where does state change? *(only in `update` — view is pure)*



**Quick check** (try it before peeking):

· Predict · B ★** — Iced model, `n = 0`, messages applied in
order: `Inc`, `Inc`, `Dec`, `Dec`, `Dec`. (a) What does `view` display?
(b) `view` is called twice with no message between — can the two
rendered strings differ? Why/why not, in one clause.

<details>
<summary>Answer</summary>

— (a) `"-1"`.** 0→1→2→1→0→−1; `view` formats `n`
**[compiled: std analog; companion source test asserts the
3-message prefix → 1]**. (b) No — `view(&self)` cannot mutate `n`, so repeated calls
with no intervening `update` render identically (the fresh `String`
allocates, but the *value* is pure) ★. This is precisely the
discipline MonoBehaviour lacks: in Unity two `OnGUI` passes can
disagree because anything may mutate between them.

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

**Do it now (60 seconds, before scrolling):** one command + one button; measure bundle vs Electron baseline in README.
**Checkpoint:** Backend/frontend split? *(Rust commands + web UI; permissions in Tauri 2 capability files (`capabilities/*.json`), not just tauri.conf.json; the frontend needs `withGlobalTauri: true` or the `@tauri-apps/api/core` import — `window.__TAURI__` is not injected by default. UNVERIFIED here: no Tauri companion.)*



**Quick check** (try it before peeking):

· Fix · A ★** — Fresh Tauri 2 scaffold. Rust registers
`greet`; the page's button does
`window.__TAURI__.core.invoke('greet', { name: 'ada' })` and throws
`TypeError: Cannot read properties of undefined (reading 'core')`
before any "command not found". Give the one-line config fix *or*
the one-line import fix that makes the call reach Rust (name which
you'd ship for a bundled app, one clause).

<details>
<summary>Answer</summary>

—** ship the import: `import { invoke } from
'@tauri-apps/api/core'` and call `invoke('greet', { name: 'ada' })`.
The config alternative is `"app": { "withGlobalTauri": true }` in
`tauri.conf.json`, which injects `window.__TAURI__` **[docs: Tauri v2
config reference]**. (Bundled apps should import — global injection
exposes the IPC surface to any script in the page; either way the
error is *missing injection*, not a missing command.) ★ The lesson's
snippet assumes the global exists by default; in Tauri 2 it doesn't.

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
// let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
// // (wgpu 31: request_device takes ONE argument — no `None`)
// // surface configure → frame → encoder (command encoder) → begin_render_pass → submit → present:
// // the cleared frame appears only after queue.submit + surface frame present.
// // Triangle adds a shader module + pipeline + draw(3, ..) — see the wgpu examples repo.
fn main() { println!("wgpu shape — see comment for the call chain"); }
```

**Do it now (60 seconds, before scrolling):** clear-to-colour first (no geometry); then the tutorial triangle.
**Gotcha:** validation errors are your debugger — enable `validation` feature early.
**Checkpoint:** wgpu vs egui (17.1)? *(raw GPU API vs batteries-included immediate GUI)*



**Quick check** (try it before peeking):

· Write-3 · B ★** — Write the 3 lines instance → adapter →
(device, queue) for **wgpu 31** with `pollster::block_on`, in a fn
returning `Result<_, Box<dyn Error>>`. (The lesson's
`request_device(&desc, None)` form is not accepted.)

<details>
<summary>Answer</summary>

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
fn main() {
    // A real app wires plugins + systems; `App::new()` alone opens NO window.
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, integrate)
        .run();
}
fn setup(mut commands: Commands) {
    commands.spawn((Transform::default(), Velocity(120.0)));
}
```

**Do it now (60 seconds, before scrolling):** one entity + integrate system + `window` plugin; move it with V.
**Checkpoint:** ECS vs OOP inheritance? *(data + free fns over inheritance trees)*



**Quick check** (try it before peeking):

· MCQ · A ★** — You uncomment 17.5 verbatim and run it.
What happens on screen and in `integrate`?
A. A window opens and `integrate` runs every frame
B. Nothing: the `App` is dropped unused — no systems, plugins, entities or `.run()`
C. `integrate` runs once, then the program exits
D. A window opens; `integrate` panics on the empty query

<details>
<summary>Answer</summary>

— B.** `App::new()` is built and discarded; no
`add_systems`, no plugins, no spawn, no `.run()` — the process just
prints its shape line. ★ Unity auto-runs every `MonoBehaviour` on
an active GameObject; Bevy runs *only* what you register, and this
snippet registers nothing. (Fix shape: `App::new().add_plugins(DefaultPlugins)
.add_systems(Startup, setup).add_systems(Update, integrate).run()`
with `setup` spawning `(Transform, Velocity)`.)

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
fn main() { println!("macroquad shape — immediate draw calls per frame (no retained scene)"); }
```

**Do it now (60 seconds, before scrolling):** bouncing ball with velocity + wall bounce (fixed dt from 17.12's accumulator in this same unit).
**Checkpoint:** Retained scene graph? *(No — redraw everything each frame)*



**Quick check** (try it before peeking):

· Predict · B ★** — The 17.6 loop advances `x += 2.0` once
per frame. (a) Starting `x = 100.0`, at what `x` is the circle drawn
on the 3rd frame? (b) The same build at 120 fps vs 30 fps: how far
does the circle travel in one second in each case? (c) Name the
macroquad call that fixes (b) without an accumulator.

<details>
<summary>Answer</summary>

— (a) 104.0** (draw-then-advance order: 100, 102, **104**)
**[compiled]**. (b) 30 fps → 60 px/s; 120 fps → 240 px/s
**[compiled analog]** — speed is bought in frames, not seconds ★.
(c) `get_frame_time()` (macroquad) as the per-frame dt:
`x += 120.0 * get_frame_time();` (or the 17.12 accumulator if the
motion must be fixed-step). This is `Time.deltaTime`'s exact
counterpart and the lesson's snippet never calls it.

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

**Do it now (60 seconds, before scrolling):** thumbnail a photo; print dimensions before/after.
**Gotcha:** formats need features (`png`, `jpeg`…) — missing feature = runtime “format not supported”.
**Checkpoint:** `thumbnail` vs `resize` vs `resize_exact`? *(`thumbnail` = aspect-preserved fit with a fast filter; `resize` = aspect-preserved fit with your chosen filter; `resize_exact` = exact dims, may distort. Verified: 4x2 `resize(2,2)` → (2,1); `resize_exact(2,2)` → (2,2).)*



**Quick check** (try it before peeking):

· Fix · B ★★** — `opened.resize(2, 2, FilterType::Triangle)`
on a 4×2 image yields a 2×1 image, but the thumbnail *must* be
exactly 2×2. One-word fix, and state in one clause why the
Checkpoint's "thumbnail = aspect-preserved, resize = exact dims"
rule misled you.

<details>
<summary>Answer</summary>

— `resize_exact`.** `resize` fits *within* the bounds
preserving aspect (4×2 → 2×1); `resize_exact` forces 2×2
**[compiled, image 0.25.10]**. ★★ The Checkpoint's pairing is
backwards: the aspect-preserving pair is `thumbnail`/`resize`
(they differ in filter/speed — pixel (0,0) red 20 vs 29 in my
probe), and exactness belongs to a third method the lesson
never names.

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
    // WARNING: independent x/y scales STRETCH non-square art (verified:
    // red lands at (50,75) of a 200x100 -> 100x100 render). Use one uniform
    // scale s = min(w/sw, h/sh) to preserve aspect, as in the Quick check.
    let size = tree.size();
    let transform = tiny_skia::Transform::from_scale(
        width as f32 / size.width(), height as f32 / size.height());
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap.encode_png()?)
}
// Verified by test: 8x8 red-rect SVG -> PNG magic bytes present.
// (Earlier sketches pinned resvg 0.44 / FitTo — API moved; pin 0.51.)
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 17.8.
**Checkpoint:** SVG string or bytes? *(parse to `usvg::Tree` first — resvg renders the tree, not raw text)*



**Quick check** (try it before peeking):

· Write-3 · A** — In 3 lines (resvg 0.51): parse SVG text
to a tree, build the `Transform` for a 100×100 pixmap **without
distorting** a non-square SVG, render into the pixmap. (`FitTo`
is not accepted.)

<details>
<summary>Answer</summary>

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

</details>
### 17.9 `cpal` Audio Output

**Idea:** `cpal` cross-platform audio IO: `Device` → `StreamConfig` →
output stream with a data callback (sine wave = hello world).
Lifetime rule: dropping the `Stream` stops the callback — bind it
(`let _stream = ...;`, never `let _ = ...`). cpal 0.18 takes
`StreamConfig` by value; `SupportedStreamConfig` (negotiated) converts
into it via `.config()`.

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

**Do it now (60 seconds, before scrolling):** sine callback (phase accumulator per sample); stop on Enter.
**Gotcha:** callback must never block/allocate — precompute, use atomics for control.
**Checkpoint:** What's a `StreamConfig`? *(sample rate + channels + format contract)*



**Quick check** (try it before peeking):

· MCQ · B ★** — You build a cpal output stream correctly,
call `.play()`, store nothing (`let _ = stream;` dropped at the
semicolon), and hear silence. Why?
A. cpal needs `Stream::play()` on a *second*, kept handle
B. Dropping the `Stream` stops playback — the handle must live as long as the sound
C. The callback was `FnOnce`, so it fired zero times
D. `default_output_config` must be re-queried per buffer

<details>
<summary>Answer</summary>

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

</details>
### 17.10 `rodio` / `symphonia` Playback

**Idea:** `rodio` plays decoders over cpal (`Sink`); `symphonia` is the
pure-Rust decoder underneath many stacks. Playback vs decode split.

<!-- SNIP:FRAG — needs rodio -->
```rust
// Cargo.toml: rodio = "0.23"
// rodio 0.21-0.22 renamed the playback API: `OutputStream::try_default`,
// `Sink::try_new`, and `Decoder::new(BufReader)` are GONE. Current shape:
// let (_stream, handle) = rodio::OutputStreamBuilder::open_default_stream().unwrap();
// let sink = rodio::Player::connect_new(handle.as_mixer());  // or Sink in older pins
// let file = std::fs::File::open("song.ogg").unwrap();
// sink.append(rodio::Decoder::new(file).unwrap());
fn main() { println!("rodio shape — Decoder -> Player/Sink -> cpal (0.23 spellings)"); }
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 17.10.
**Checkpoint:** Decode vs playback crates? *(symphonia decodes; rodio/cpal play)*



**Quick check** (try it before peeking):

· Predict · B ★** — `rodio::Decoder::new(r)` where
(a) `r` is garbage bytes, (b) `r` is a valid WAV header declaring
8000 data bytes but the file ends after 1000. For each: does the
failure surface at `Decoder::new`, or later — and if later, where?

<details>
<summary>Answer</summary>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 17.11.
**Checkpoint:** Window tool GUI in an afternoon → ? *(egui)*



**Quick check** (try it before peeking):

· Fix · A** — `pick("game_ecs")` returns
`"std first; …"`. Using 17.11's own match arms, fix the *call*
(one changed line) so it returns `"bevy"`. Then name the design
change (one clause) that would make this class of bug a compile
error.

<details>
<summary>Answer</summary>

—** `pick("game-ecs")` (hyphen; the underscore falls to
the default arm) **[compiled]**. Design fix: an `enum Job { … }`
(or consts) so a misspelled/underscore key is E0433/E0599 at
compile time instead of a silent default-arm string at runtime ★.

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
    *acc += frame_dt.min(step * 5.0); // hitch guard IN the loop (a 10s hitch = 600 steps otherwise)
    let mut steps = 0;
    while *acc >= step && steps < 5 { *acc -= step; steps += 1; }
    if steps >= 5 { *acc = 0.0; } // drop backlog instead of spiralling
    steps
}
fn main() {
    let a = Vec2 { x: 0.0, y: 0.0 };
    let b = Vec2 { x: 10.0, y: 20.0 };
    let mut acc = 0.0f32;
    println!("mid={:?} steps={}", a.lerp(b, 0.5), fixed_step(&mut acc, 0.05, 1.0 / 60.0));
}
```

**Do it now (60 seconds, before scrolling):** the cap is already IN `fixed_step` above — feed a 10 s frame_dt and confirm it returns 5 steps, not 600. Note: this `lerp` extrapolates for t outside [0,1], unlike Unity's clamped `Vector3.Lerp`.
**Checkpoint:** Why fixed step? *(deterministic physics; rendering interpolates with leftover acc)* Note the f32 trap in this very example: a 0.05 s frame against a 1/60 step runs **2** steps, not 3 — the f32 remainder 0.016666664 falls just short of step 0.016666668 (verified). Fixed-step code in f32 needs an epsilon or f64 accumulator.

---

**Next:** [Unit 18 — Systems, no_std & Embedded Deep](u18-systems-embedded.md) ·
Atlas: [`../LIBRARIES.md` §13–§14`](../LIBRARIES.md)
---


**Quick check** (try it before peeking):

· Write-3 · B ★★** — Write 3 lines that add a
spiral-of-death guard inside `fixed_step` (cap the accumulator
and/or the steps per frame, dropping excess time). Your guard must
keep the normal case intact: `fixed_step(&mut 0.0, 0.05, 1.0/60.0)`
still runs its usual number of steps.

<details>
<summary>Answer</summary>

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

</details>
---

## Appendix — Executed Deep Examples (kept)

> Kept after Wave-2 audit (2026-12-25): the other eleven appendix drafts were deleted — they pinned superseded/absent APIs (incl. the removed resvg `FitTo` and a pseudocode wgpu fence). This one is std-only and executed-verified.

### Appendix 17.12 game-loop math — fixed timestep + lerp (kept)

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

**Do it now (60 seconds, before scrolling):** replace `0.02` with `0.05` — two fixed steps execute and `pos` creeps closer to `(100, 50)`.
**Gotcha:** never let `accumulator` grow unbounded — spiral of death: cap it (e.g. `accumulator.min(0.25)`) so a hiccup doesn't tunnel forever.
**Checkpoint:** After one 20 ms frame, how many simulation steps ran and what is `pos`? *(Answers: one step; `pos = (10.0, 5.0)` — 10% of the way from `(0,0)` to `(100,50)`.)*

---

**Back to:** [`../LESSONS.md`](../LESSONS.md) (index) ·
[`../LIBRARIES.md`](../LIBRARIES.md) §13 GUI/graphics/games · §14 audio/video ·
**Next:** [Unit 18 — Systems & Embedded](u18-systems-embedded.md) ·
fixes: [`../STACKOVERFLOW.md`](../STACKOVERFLOW.md)
