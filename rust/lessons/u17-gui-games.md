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
---

## Appendix — Deep Examples (subagent draft, preserved)

> Drafted in parallel by a subagent; std blocks executed-verified by their author (17.12 fixed-timestep assert `(10.0, 5.0)`). Preserved verbatim after the micro-lessons.

### 17.1 egui — immediate-mode UI

**Idea:** egui is immediate mode: you re-describe the entire UI every frame
(~60 Hz); there is no retained widget tree to mutate. `egui::CentralPanel`
holds the frame's central area and `ui.label`/`ui.button` emit shapes for
this frame only. Frame model: egui gathers input, you build UI through the
`egui::Context` in `App::update`, egui paints, and hands back widget responses
(`clicked()`, `changed()`) that are true for exactly one frame.

<!-- SNIP:FRAG — needs eframe (+egui) -->
```rust
// Cargo.toml: eframe = "0.31", egui = "0.31"
use eframe::egui;

struct MyApp { value: f32 }

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("hello, egui");
            ui.add(egui::Slider::new(&mut self.value, 0.0..=100.0));
            if ui.button("click me").clicked() {
                // one-shot action — true for this frame only
            }
        });
    }
}

fn main() {
    let _ = eframe::run_native(
        "egui demo",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Box::new(MyApp { value: 42.0 })),
    );
}
```

**Try it:** swap the slider for `ui.text_edit_singleline(&mut text)` — state lives in `MyApp`, never in egui.
**Gotcha:** immediate mode rebuilds the UI each frame; keep egui handles (ids, responses) within one `update` call only.
**Checkpoint:** Where does UI state live between frames? *(Answers: in your own struct — egui widgets are rebuilt every frame.)*

### 17.2 iced — Elm architecture

**Idea:** Elm-arch GUI: `Model` holds state, `update(&mut self, msg) -> Task<Message>` transforms it, `view(&self) -> Element<Message>` renders declaratively; the runtime turns user events into messages and feeds them back to `update`.

<!-- SNIP:FRAG — needs iced -->
```rust
// Cargo.toml: iced = "0.13"
use iced::{widget::{button, column, text}, Element, Task};

#[derive(Debug, Clone, Copy)]
enum Message { Clicked }

struct Model { count: i32 }

impl Model {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Clicked => self.count += 1,
        }
        Task::none()
    }

    fn view(&self) -> Element<Message> {
        column![
            text!("count: {}", self.count),
            button("increment").on_press(Message::Clicked),
        ]
        .into()
    }
}

fn main() -> iced::Result {
    iced::run("iced demo", Model::update, Model::view)
}
```

**Try it:** add a `Reset` message variant, its `update` arm, and a second button in `view`.
**Gotcha:** every user event must be a `Message` variant — the type is the event bus; a new control means a new variant, arm, and view branch.
**Checkpoint:** Besides the next model, what does `update` return? *(Answers: a `Task`/command — side effects such as async work.)*

### 17.3 Tauri — desktop shell

**Idea:** Tauri pairs a Rust backend with a web frontend in the system webview. Frontend JS calls Rust via `invoke("<cmd>")`; Rust exposes `#[tauri::command]` functions; `tauri::Builder` wires the handler and runs the app.

<!-- SNIP:FRAG — needs tauri (+tauri-build) -->
```rust
// Cargo.toml: tauri = { version = "2", features = ["cli"] }, tauri-build = "2"
// src-tauri/ holds the Rust side; the web frontend is bundled and loaded into the webview
#[tauri::command]
fn greet(name: String) -> String {
    format!("hello, {name}")
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**Try it:** add `fn add(a: i32, b: i32) -> i32 { a + b }` to the handler; call it from JS with `window.__TAURI__.core.invoke("add", {a, b})`.
**Gotcha:** commands run on a thread pool — never block one; long work freezes the UI, spawn async tasks instead.
**Checkpoint:** How does JavaScript reach Rust? *(Answers: `invoke("<command>")` → a `#[tauri::command]` fn registered in the invoke handler.)*

### 17.4 wgpu — clear + triangle (shape)

**Idea:** wgpu is explicit, low-level GPU: request an adapter and device, get a queue, configure a surface from a window, then each frame record a `RenderPass` — clear, set pipeline, `draw`, `queue.submit`. This lesson names the calls only; shaders, vertex buffers, and bind groups are a later unit.

<!-- SNIP:FRAG — needs wgpu (+winit, raw-window-handle) -->
```rust
// shape only — shader module, pipeline, vertex buffer omitted
let adapter = wgpu::Adapter::request_adapter(&...).await.unwrap();
let (device, queue) = adapter.request_device(&..., None).await.unwrap();
let surface = ...; // from the winit window
surface.configure(&device, &config); // size, format, present mode

loop {
    let frame = surface.get_current_texture().unwrap();
    let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    {
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
        });
        rpass.set_pipeline(&pipeline); // <- full pipeline code not shown
        rpass.draw(0..3, 0..1);         // <- triangle: 3 vertices, 1 instance
    }
    queue.submit(std::iter::once(encoder.finish()));
    frame.present();
}
```

**Try it:** clear with a colour that sines over time — proves the frame loop, not the pipeline, owns clearing.
**Gotcha:** init is async (`request_adapter`/`request_device`) but per-frame recording is synchronous; call `surface.configure` again on resize.
**Checkpoint:** Which two objects must exist before `begin_render_pass`? *(Answers: the `device` (to make the encoder) and a surface texture view as the color attachment.)*

### 17.5 bevy — ECS basics

**Idea:** Bevy is `App` plus ECS: `Component` structs hold data, `System` functions run with `Query<&Component>` reads and `Query<&mut Component>` writes; `App::new().add_plugins(DefaultPlugins).add_systems(Update, system).run()` drives the fixed-tick game loop.

<!-- SNIP:FRAG — needs bevy -->
```rust
// Cargo.toml: bevy = "0.15"
use bevy::prelude::*;

#[derive(Component)]
struct Player;
#[derive(Component)]
struct Position { x: f32, y: f32 }

fn move_system(mut query: Query<&mut Position, With<Player>>) {
    for mut pos in &mut query {
        pos.x += 1.0;
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Player, Position { x: 0.0, y: 0.0 }));
        })
        .add_systems(Update, move_system)
        .run();
}
```

**Try it:** add a `Velocity` component and a second system reading `(&Position, &Velocity)`.
**Gotcha:** two systems borrowing `&mut Position` in the same schedule conflict — Bevy's scheduler rejects overlapping writes; split systems or narrow with `Query` filters.
**Checkpoint:** What does `Query<&mut Position, With<Player>>` select? *(Answers: entities that have both `Position` and a `Player` marker component.)*

### 17.6 macroquad — 2D draw loop

**Idea:** macroquad: one `async fn main` under `#[macroquad::main]`. Each frame: `clear_background`, draw calls (`draw_circle`, `draw_text`, `draw_rectangle`), then `next_frame().await` yields to the engine. No ECS, no boilerplate — an immediate draw loop.

<!-- SNIP:FRAG — needs macroquad -->
```rust
// Cargo.toml: macroquad = "0.4"
use macroquad::prelude::*;

#[macroquad::main("shapes")]
async fn main() {
    let mut x: f32 = 100.0;
    loop {
        clear_background(BLACK);
        draw_circle(x, 200.0, 40.0, RED);
        draw_text("bounce", 20.0, 20.0, 30.0, WHITE);
        x += 2.0;
        if x > screen_width() {
            x = 0.0;
        }
        next_frame().await;
    }
}
```

**Try it:** draw a second circle whose radius pulses with `get_time()`.
**Gotcha:** macroquad keeps no animation state for you — it lives in ordinary Rust variables across loop iterations; forgetting `next_frame().await` pegs a CPU core.
**Checkpoint:** Where does per-frame animation state live? *(Answers: in ordinary Rust variables across loop iterations — macroquad retains nothing.)*

### 17.7 image — IO and transforms

**Idea:** `image` decodes PNG/JPEG/WebP/etc into `DynamicImage` (format-agnostic pixels), then `.resize`, `.rotate90`, `.grayscale`, `.save("out.png")` — the encoder is inferred from the file extension.

<!-- SNIP:FRAG — needs image -->
```rust
// Cargo.toml: image = "0.25"
use image::imageops::FilterType;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let img = image::open("input.png")?;        // DynamicImage, auto-decoded
    let thumb = img.resize(300, 200, FilterType::Triangle);
    thumb.save("thumb.png")?;                   // PNG from extension
    let gray = img.grayscale();
    gray.save("gray.jpg")?;
    Ok(())
}
```

**Try it:** chain `.rotate90()` then `image::imageops::blur(&img, 2.0)` and save both; inspect outputs.
**Gotcha:** `DynamicImage` decodes lazily, but decoded pixels cost memory — resize before saving, and don't hold many large images at once.
**Checkpoint:** What decides `save`'s output format? *(Answers: the file extension — image infers the encoder from it.)*

### 17.8 tiny-skia + resvg — SVG to raster

**Idea:** `usvg` parses SVG text into a paint tree, `resvg` renders it into a `tiny_skia::Pixmap`, and `Pixmap::save_png` writes the raster — vectors become pixels with no GPU involved.

<!-- SNIP:FRAG — needs resvg + tiny-skia (+usvg) -->
```rust
// Cargo.toml: resvg = "0.39", tiny-skia = "0.8", usvg = "0.39"
use resvg::tiny_skia::Pixmap;
use usvg::Tree;

let svg = r#"<svg width="200" height="200"><circle cx="100" cy="100" r="50" fill="gold"/></svg>"#;
let tree = Tree::from_str(svg, &usvg::TreeParsing::default()).unwrap();
let size = tree.size();
let mut pixmap = Pixmap::new(size.width() as u32, size.height() as u32).unwrap();
resvg::render(&tree, usvg::FitTo::Zoom(1.0), None, &mut pixmap);
pixmap.save_png("icon.png").unwrap();
```

**Try it:** replace `fill="gold"` with `fill="none"` plus a `stroke` — vector attributes map directly to paint.
**Gotcha:** resvg needs the SVG's intrinsic size — supply `viewBox`/`width`/`height` or the pixmap clips the drawing.
**Checkpoint:** Which crate parses, which rasterises, which holds pixels? *(Answers: usvg → tree; resvg → render; tiny-skia `Pixmap` → pixels and PNG.)*

### 17.9 cpal — audio output

**Idea:** cpal: pick the default output device, build an output stream with a `StreamConfig` (sample rate, channels, buffer size), fill `&mut [f32]` in the callback with samples (a sine wave), then `stream.play()`.

<!-- SNIP:FRAG — needs cpal -->
```rust
// Cargo.toml: cpal = "0.17"
use cpal::traits::{DeviceTrait, StreamTrait};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let device = cpal::default_output_device().ok_or("no output device")?;
    let config = device.default_output_config()?;
    let stream_config = config.into();
    let sample_rate = stream_config.sample_rate.0 as f32;
    let mut t: f32 = 0.0;

    let stream = device.build_output_stream(
        &stream_config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for sample in data.iter_mut() {
                *sample = (2.0 * std::f32::consts::PI * 440.0 * t).sin() * 0.1;
                t += 1.0 / sample_rate;
            }
        },
        |err| eprintln!("audio error: {err}"),
        None,
    )?;
    stream.play()?;
    std::thread::sleep(std::time::Duration::from_secs(2));
    Ok(())
}
```

**Try it:** change 440.0 to 880.0 — pitch doubles; change 0.1 to 0.5 — louder.
**Gotcha:** the callback runs on the real-time audio thread — no allocation, no printing, no blocking I/O inside it; precompute tables outside.
**Checkpoint:** What must the callback write per frame? *(Answers: one interleaved sample per channel into the `&mut [f32]` buffer.)*

### 17.10 rodio / symphonia — playback

**Idea:** rodio plays `Source`s through an `OutputStream`+`Sink` (decode, mix, play); symphonia is the lower-level decoder when you need format metadata, packet streams, or seeking control. `Decoder::new` turns a file into a source; `sink.append(source)` plays; `sink.sleep_until_end()` blocks until done.

<!-- SNIP:FRAG — needs rodio (+symphonia) -->
```rust
// Cargo.toml: rodio = "0.19", symphonia = "0.7"
use rodio::{Decoder, OutputStream, Sink};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (_stream, handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&handle)?;
    let file = std::fs::File::open("music.mp3")?;
    let source = Decoder::new(std::io::BufReader::new(file))?;
    sink.append(source);
    sink.sleep_until_end();
    Ok(())
}
```

**Try it:** swap `.mp3` for `.wav`/`.flac` — identical code, the decoder sniffs format; add `sink.pause()`/`sink.play()`.
**Gotcha:** `Sink` owns the mixing while it lives — drop it to stop audio; rodio decodes on background threads, so unsupported formats error at `Decoder::new`, not at symphonia codec setup.
**Checkpoint:** rodio vs symphonia — which plays, which decodes? *(Answers: rodio plays/mixes via `Source`+`Sink`; symphonia decodes packets and metadata directly.)*

### 17.11 choosing a graphics stack

**Idea:** pick the stack by need, not vibes: a printed decision table (need → stack → why) plus a `checklist` fn that returns matching stacks in code. All std-only.

<!-- SNIP:OK -->
```rust
const STACKS: &[(&str, &str, &str); 10] = &[
    ("desktop tool, immediate UI",   "egui + eframe", "rebuild UI every frame; zero retained state"),
    ("desktop app with web UI",      "Tauri",         "Rust backend + system webview, `invoke` commands"),
    ("Elm-arch GUI",                 "iced",          "Model/Update/View, message-driven"),
    ("raw GPU, full control",        "wgpu",          "explicit device/queue/render-pass, verbose by design"),
    ("2D game, batteries included",  "bevy",          "App + ECS + Query systems"),
    ("quick 2D prototype",           "macroquad",     "one async draw loop, draw_circle/draw_text"),
    ("image IO and transforms",      "image",         "DynamicImage: open, resize, save"),
    ("SVG → raster",                 "tiny-skia + resvg", "usvg tree → resvg render → tiny_skia Pixmap"),
    ("low-level audio output",       "cpal",          "stream callback filling f32 buffers"),
    ("play/decode audio files",      "rodio (+symphonia)", "Decoder → Source → Sink; symphonia for packet-level decode"),
];

fn checklist<'a>(needs: &'a [&'a str]) -> Vec<&'a str> {
    let mut picks = Vec::new();
    for (need, stack, _why) in STACKS {
        if needs.contains(need) {
            picks.push(*stack);
        }
    }
    picks
}

fn main() {
    for (need, stack, why) in STACKS {
        println!("{need:<30} -> {stack:<22}  ({why})");
    }
    let pick = checklist(&["2D game, batteries included", "raw GPU, full control"]);
    println!("picks: {pick:?}");
    assert_eq!(pick, ["wgpu", "bevy"]);
}
```

**Try it:** extend `checklist` to return `(stack, why)` tuples and print only the "why" for your chosen need.
**Gotcha:** overlapping needs stack — two entries can both match; `checklist` returns all of them, you still decide priority.
**Checkpoint:** What does `checklist(&["2D game, batteries included", "raw GPU, full control"])` return? *(Answers: `["wgpu", "bevy"]` — in `STACKS` declaration order.)*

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