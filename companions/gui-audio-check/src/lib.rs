//! Compile-checked (and partly executed) shapes behind Unit 17.1–17.10.
//! Versions pinned in Cargo.toml: eframe 0.38, iced 0.14, wgpu 31,
//! macroquad 0.4, cpal 0.18, rodio 0.23. GUI `run_*` fns are checked, not
//! launched (no display automation); cpal enumeration, rodio WAV decode
//! and a wgpu adapter request DO execute in tests on this host.
//! tauri/bevy are NOT compile-checked here (see companions/README).

// ---- 17.1 eframe/egui immediate mode (compile-checked, not launched) ------

pub struct CounterApp {
    pub count: i32,
}

impl eframe::App for CounterApp {
    // eframe 0.38 replaced `update(ctx, frame)` + CentralPanel with a
    // direct `ui(&mut Ui, frame)` method.
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        if ui.button("click me").clicked() {
            self.count += 1;
        }
        ui.label(format!("count = {}", self.count));
    }
}

#[allow(dead_code)]
fn run_counter() -> eframe::Result {
    let opts = eframe::NativeOptions::default();
    eframe::run_native(
        "demo",
        opts,
        Box::new(|_cc| Ok(Box::new(CounterApp { count: 0 }))),
    )
}

// ---- 17.2 iced Elm architecture (compile-checked, not launched) -----------

#[derive(Debug, Clone)]
pub enum Msg {
    Inc,
    Dec,
}

#[derive(Default)]
pub struct Model {
    pub n: i32,
}

impl Model {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn update(&mut self, m: Msg) {
        match m {
            Msg::Inc => self.n += 1,
            Msg::Dec => self.n -= 1,
        }
    }
    pub fn view(&self) -> iced::Element<'_, Msg> {
        iced::widget::text(format!("{}", self.n)).into()
    }
}

#[allow(dead_code)]
fn run_iced() -> iced::Result {
    // iced 0.14: application(boot, update, view) + .title(..) builder.
    // (Boot is a fn returning initial state, NOT a title string — E0277 otherwise.)
    iced::application(Model::new, Model::update, Model::view)
        .title("counter")
        .run()
}

// ---- 17.4 wgpu instance -> adapter (executed in test) ---------------------

/// Instance -> adapter request (17.4 call chain, minus surface/window).
/// Returns the backend name string, or the request error text.
pub fn request_adapter_name() -> String {
    let instance = wgpu::Instance::default();
    match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())) {
        Ok(adapter) => format!("{:?}", adapter.get_info().backend),
        Err(e) => format!("no adapter: {e}"),
    }
}

// ---- 17.9 cpal device enumeration (executed in test) -----------------------

use cpal::traits::{DeviceTrait as _, HostTrait as _};

/// Names of output devices the host reports (may be empty headless).
pub fn output_device_names() -> Vec<String> {
    let host = cpal::default_host();
    match host.output_devices() {
        // cpal 0.18: Device::name() is gone — use description().name().
        Ok(devices) => devices
            .filter_map(|d| d.description().ok())
            .map(|desc| desc.name().to_string())
            .collect(),
        Err(_) => Vec::new(),
    }
}

// ---- 17.10 rodio decode without a playback device --------------------------

/// Decode a WAV from memory and report its duration (no audio output).
pub fn wav_duration_secs(wav: Vec<u8>) -> Option<f64> {
    use rodio::Source as _; // total_duration() lives on the Source trait
    let decoder = rodio::Decoder::new(std::io::Cursor::new(wav)).ok()?;
    decoder.total_duration().map(|d| d.as_secs_f64())
}

/// Minimal valid PCM WAV (8-bit mono silence) built byte-by-byte.
pub fn tiny_silence_wav(samples: u32) -> Vec<u8> {
    let mut v = Vec::with_capacity(44 + samples as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + samples).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&8000u32.to_le_bytes()); // sample rate
    v.extend_from_slice(&8000u32.to_le_bytes()); // byte rate (8-bit mono)
    v.extend_from_slice(&1u16.to_le_bytes()); // block align
    v.extend_from_slice(&8u16.to_le_bytes()); // bits per sample
    v.extend_from_slice(b"data");
    v.extend_from_slice(&samples.to_le_bytes());
    v.extend(std::iter::repeat(128u8).take(samples as usize)); // silence (8-bit bias)
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iced_model_logic_runs() {
        let mut m = Model::default();
        m.update(Msg::Inc);
        m.update(Msg::Inc);
        m.update(Msg::Dec);
        assert_eq!(m.n, 1);
    }

    #[test]
    fn cpal_enumerates_output_devices() {
        let names = output_device_names();
        println!("audio output devices ({}) : {names:?}", names.len());
        // Executed: enumeration itself must not panic/error the test.
    }

    #[test]
    fn rodio_decodes_wav_headless() {
        // 8000 samples at 8000 Hz = exactly 1.0 s.
        let secs = wav_duration_secs(tiny_silence_wav(8000)).expect("wav decodes");
        assert!((secs - 1.0).abs() < 0.01, "duration {secs}");
    }

    #[test]
    fn wgpu_adapter_request_completes() {
        let info = request_adapter_name();
        println!("wgpu adapter: {info}");
        // Executed: request completes (adapter found, or a clean error).
    }
}
