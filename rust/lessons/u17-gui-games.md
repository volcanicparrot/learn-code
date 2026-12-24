# Unit 17 — GUI, Graphics & Games (12 micro-lessons)

> **Before you start:** Units 1–12. FRAG = needs the named crate
> (`cargo add <crate>`); OK = std-only verified here.
> Atlas: [`LIBRARIES.md` §13–§14`](../LIBRARIES.md)

---

### 17.1 `egui` Immediate Mode

**Idea:** immediate-mode GUI (`eframe`/`egui`): every frame, you describe the UI again (`ui.button(..)`); no widget tree to keep in sync. Fastest path to a working window.

<!-- SNIP:FRAG — needs eframe -->
```rust
// Cargo.toml: eframe = "0.29"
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
//     eframe::run_native("demo", opts, Box::new(|_| Box::new(App { count: 0 })))
// }
fn main() { println!("egui shape — immediate mode, rebuilt every frame"); }
```

**Try it:** counter app (button+label) — the hello-world of egui.
**Gotcha:** state lives in *your* struct, not in widgets — design state first.
**Checkpoint:** Immediate vs retained? *(describe-every-frame vs persistent widget tree)*

### 17.2 `iced` (Elm Architecture)

**Idea:** `iced` — Elm-style `State + Message -> update -> view`. Predictable data flow; pure `view(&self)`.

<!-- SNIP:FRAG — needs iced -->
```rust
// Cargo.toml: iced = "0.13"
// #[derive(Debug, Clone)]
// enum Msg { Inc, Dec }
// struct Model { n: i32 }
// impl Model {
//     fn update(&mut self, m: Msg) { match m { Msg::Inc => self.n += 1, Msg::Dec => self.n -= 1 } }
//     fn view(&self) -> iced::Element<'_, Msg> { iced::widget::text(format!("{}", self.n)).into() }
// }
// fn main() -> iced::Result { iced::run("counter", Model::default, Model::update, Model::view) }
fn main() { println!("iced shape — Elm loop: update + view"); }
```

**Try it:** Inc/Dec counter + reset button.
**Checkpoint:** Where does state change? *(only in `update` — view is pure)*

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

### 17.7 `image` Crate IO

**Idea:** `image` decode/encode (png/jpeg/gif/webp…), resize/filter,
save. `DynamicImage` is the canvas type.

<!-- SNIP:FRAG — needs image -->
```rust
// Cargo.toml: image = "0.25"
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // let mut img = image::open("in.png")?;
    // img = img.thumbnail(256, 256);
    // img.save("thumb.png")?;
    println!("image shape — open/resize/save");
    Ok(())
}
```

**Try it:** thumbnail a photo; print dimensions before/after.
**Gotcha:** formats need features (`png`, `jpeg`…) — missing feature = runtime “format not supported”.
**Checkpoint:** `thumbnail` vs `resize`? *(aspect-preserved fit vs exact dims)*

### 17.8 `resvg` / `tiny-skia`

**Idea:** `resvg` parses SVG → `tiny-skia` rasterizes to a `Pixmap`
(pixels you own). Render-to-image without a browser.

<!-- SNIP:FRAG — needs resvg + tiny-skia -->
```rust
// Cargo.toml: resvg = "0.44", tiny-skia = "0.11"
// let svg = std::fs::read_to_string("icon.svg")?;
// let mut pixmap = tiny_skia::Pixmap::new(256, 256).unwrap();
// resvg::render(&usvg::Tree::from_str(&svg, &Default::default()).unwrap(),
//               resvg::FitTo::Size(256, 256), tiny_skia::Transform::default(), pixmap.as_mut()).unwrap();
// pixmap.save_png("icon.png")?;
fn main() { println!("svg -> pixmap -> png"); }
```

**Checkpoint:** SVG string or bytes? *(parse to `usvg::Tree` first — resvg renders the tree, not raw text)*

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
**Checkpoint:** Why fixed step? *(deterministic physics; rendering interpolates with leftover acc)*

---

**Next:** [Unit 18 — Systems, no_std & Embedded Deep](u18-systems-embedded.md) ·
Atlas: [`../LIBRARIES.md` §13–§14`](../LIBRARIES.md)