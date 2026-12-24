# Unit 18 — Systems, `no_std` & Embedded Deep (12 micro-lessons)

> **Before you start:** Units 1–15, plus [`u14-track-primers.md`](u14-track-primers.md)
> §14.7–14.9 and §14.12 for the first pass at mmap, signals and the
> cross-compile loop. This unit goes deeper: what `core`/`alloc`/`std`
> actually give you, the `no_std` crate shape, `embedded-hal`, Embassy,
> RTIC, fixed-capacity collections, deferred logging, the flash-and-log
> loop, full `mmap` invariants, signal handling, memory layout and
> allocator awareness. Every lesson is one part: **Idea → Example →
> Try it → Gotcha → Checkpoint**. Type every `SNIP:OK` block; `SNIP:FRAG`
> blocks name the crate or target they need.
>
> **How `SNIP:OK` works in a `no_std` unit:** those blocks use only
> `core`/`alloc` shapes that *also* compile under `std` on the host, so
> `verify_snips.py` can compile them verbatim with `rustc --edition 2024`.
> Identical code runs on a bare-metal target once `#![no_std]` is set —
> the difference is which crates are linked, not the syntax.
>
> Reference: [`LIBRARIES.md` §16 (embedded & no_std)](../LIBRARIES.md)
> and [§10 (filesystem, OS & processes)](../LIBRARIES.md) ·
> previous: [Unit 15](u15-graduation.md) · index: [`LESSONS.md`](../LESSONS.md)

**One-sentence version:** `core` is always there, `alloc` adds a heap
behind an allocator you supply, `std` adds an OS; embedded Rust opts down
to `core`, then buys back exactly what the board needs.

---

### 18.1 `core` vs `alloc` vs `std` Layers

**Idea:** three nested layers. `core` = language primitives, traits,
slices, iterators, `Option`/`Result` — no heap, no OS, no panic unwind
policy of its own. `alloc` adds `Vec`, `String`, `Box`, `Arc` *given a
global allocator*. `std` adds `fs`, `net`, `thread`, `time`, panics that
unwind, and the default allocator. Writing `core::` paths and `extern
crate alloc;` in a `std` program compiles cleanly — the same code drops
straight into `no_std`.

<!-- SNIP:OK -->
```rust
extern crate alloc;
use alloc::vec::Vec;
use core::cmp::min;
use core::ops::Add;

#[derive(Debug, Clone, Copy)]
struct MilliVolts(u32);

impl Add for MilliVolts {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { MilliVolts(self.0 + rhs.0) }
}

fn total(readings: &[MilliVolts]) -> MilliVolts {
    readings.iter().copied().fold(MilliVolts(0), |a, b| a + b)
}

fn main() {
    let mut readings: Vec<MilliVolts> = Vec::new(); // alloc layer
    readings.push(MilliVolts(3300));
    readings.push(MilliVolts(1200));
    println!("{:?} (capped at {})", total(&readings), min(4000u32, 8192));
    // core-only on the MCU: drop the Vec, use a &[MilliVolts] slice.
}
```

**Try it:** delete `extern crate alloc` and the `Vec`, take
`&[MilliVolts]` only, and confirm `core::cmp::min` + `core::ops::Add`
still compile on their own.
**Gotcha:** `core::fmt::Write` is not `std::fmt::Write`; `format!` and
`println!` live in `alloc`/`std`, so `no_std` without `alloc` uses
`core::write!` into a fixed buffer instead.
**Checkpoint:** Which layer provides `Vec`, and what must exist before
it works? *(Answers: `alloc`; a registered global allocator.)*

### 18.2 `#![no_std]` Crate Shape

**Idea:** a `no_std` library starts with `#![no_std]` and imports from
`core` (plus `extern crate alloc;` if it needs a heap). A `no_std`
*binary* also needs `#![no_main]` (no `std` runtime to call `main`),
an entry point from the CPU runtime crate (`cortex-m-rt`,
`riscv-rt`), and **exactly one `#[panic_handler]`** in the final binary.
Libraries declare `#![no_std]` and leave the panic handler to the
binary — two panic handlers in one link is an error.

<!-- SNIP:FRAG — needs no_std target, cortex-m-rt + panic-halt -->
```rust
// src/lib.rs — library crate, no panic handler here
#![no_std]
extern crate alloc;
use core::panic::PanicInfo;

pub fn checksum(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0u16, |acc, b| acc.wrapping_add(u16::from(*b)))
}

// src/main.rs — binary crate shape (thumbv7em-none-eabihf)
#![no_std]
#![no_main]
use cortex_m_rt::entry;
use panic_halt as _; // provides #[panic_handler]: halts on panic

#[entry]
fn main() -> ! {
    let sum = my_crate::checksum(&[1, 2, 3]);
    loop { core::hint::black_box(sum); } // never returns; no std to exit to
}

// #[panic_handler] fn panic(_: &PanicInfo) -> ! { loop {} } // only if no panic-halt
```

**Try it:** add `#![no_std]` to a host `cargo build` and read the
`#[panic_handler]` / `eh_personality` errors — that's the missing
runtime, not a syntax mistake.
**Gotcha:** `panic = "abort"` in `[profile.*]` avoids unwind symbols on
bare metal; a `no_std` binary cannot return from `main` — its signature
is `-> !`.
**Checkpoint:** Who supplies `#[panic_handler]` in a real firmware
build? *(Answers: the final binary, via `panic-halt`/`panic-probe` or its own one handler; never the library.)*

### 18.3 `embedded-hal` Traits (and Mocking Them)

**Idea:** `embedded-hal` 1.0 defines hardware-independent traits:
`digital::OutputPin` (`set_high`, `set_low`), `digital::InputPin`
(`is_high`, `is_low`), `i2c::I2c`, `spi::SpiBus`, `delay::DelayNs`.
Drivers depend on the trait, never on a chip PAC. On the host you can
implement the same trait on a plain struct and unit-test the driver
logic with zero hardware.

<!-- SNIP:FRAG — needs embedded-hal = "1" -->
```rust
// Cargo.toml: embedded-hal = "1"
use core::convert::Infallible;
use embedded_hal::digital::{InputPin, OutputPin};

fn blink<P: OutputPin>(led: &mut P, times: u32) -> Result<(), P::Error> {
    for _ in 0..times {
        led.set_high()?;
        led.set_low()?;
    }
    Ok(())
}

fn mirror<I: InputPin, O: OutputPin>(sensor: &I, led: &mut O)
    -> Result<(), O::Error>
{
    if sensor.is_high().map_err(|_| unreachable!())? { led.set_high()? }
    else { led.set_low()? }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct MockPin { state: bool, edges: usize }
    impl OutputPin for MockPin {
        type Error = Infallible;
        fn set_low(&mut self) -> Result<(), Self::Error> {
            self.state = false; self.edges += 1; Ok(())
        }
        fn set_high(&mut self) -> Result<(), Self::Error> {
            self.state = true; self.edges += 1; Ok(())
        }
    }
    impl InputPin for MockPin {
        type Error = Infallible;
        fn is_high(&self) -> Result<bool, Self::Error> { Ok(self.state) }
        fn is_low(&self) -> Result<bool, Self::Error> { Ok(!self.state) }
    }
    #[test]
    fn three_blinks_six_edges() {
        let mut pin = MockPin { state: false, edges: 0 };
        blink(&mut pin, 3).unwrap();
        assert_eq!(pin.edges, 6);
    }
}
```

**Try it:** give `MockPin` a `Vec<(usize, bool)>` log and assert the
exact high/low sequence, not just the edge count.
**Gotcha:** embedded-hal 0.2 had `toggle()` on `OutputPin`; 1.0 removed
it — check the version in `Cargo.toml` before trusting a tutorial.
**Checkpoint:** Why do drivers take `P: OutputPin` instead of a chip
type? *(Answers: one trait boundary lets any MCU or mock implement it.)*

### 18.4 Embassy Async Embedded

**Idea:** Embassy gives a single-core cooperative async executor plus
interrupt-driven timers and peripherals. An `#[embassy_executor::task]`
is a `Future` polled by the executor; `.await` on a timer or DMA
transfer lets the CPU sleep (WFI) instead of spinning in a delay loop,
and hardware interrupts wake the task. No OS threads, no per-task
stacks — futures are state machines stored in static memory sized at
compile time.

<!-- SNIP:FRAG — needs embassy-executor, embassy-time, embassy-stm32 -->
```rust
// Cargo.toml: embassy-executor, embassy-time, embassy-stm32 (features per chip)
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use embassy_stm32::gpio::{Level, Output, Pin, OutputDrive};

#[embassy_executor::task]
async fn blink(mut led: Output<'static>) -> ! {
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(500)).await;
        led.set_low();
        Timer::after(Duration::from_millis(500)).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    let led = Output::new(p.PC13, Level::Low, OutputDrive::Standard);
    spawner.spawn(blink(led)).unwrap();
    // main can await a channel, sensor read, or core::future::pending().await
}
```

**Try it:** spawn two tasks, one blinking at 500 ms and one reading a
button with `Input::wait_for_high().await`; confirm they interleave
without `unsafe` or an RTOS.
**Gotcha:** task arguments must be `'static` and `Send`; blocking loops
or `cortex_m::asm::delay` inside a task starve every other task because
the executor is single-threaded.
**Checkpoint:** What makes Embassy fit an MCU without an OS? *(Answers: static-sized futures, interrupt wake-ups, WFI idle, no thread stacks.)*

### 18.5 RTIC Tasks, Priorities & Resources

**Idea:** RTIC (Real-Time Interrupt-driven Concurrency) is *not* async.
It maps Rust functions directly onto hardware interrupt vectors, assigns
static priorities, and shares data through `#[shared]` mutexes backed by
critical sections. The compile-time resource analysis proves no data
races and gives bounded worst-case latency: a higher-priority task
preempts a lower one, and `#[local]` state needs no lock at all.

<!-- SNIP:FRAG — needs rtic + stm32f4xx-hal + matching PAC -->
```rust
// Cargo.toml: rtic = "2", stm32f4xx-hal = { features = ["stm32f407"] }
#[rtic::app(device = stm32f4xx_hal::pac, dispatchers = [EXTI0])]
mod app {
    use stm32f4xx_hal::{gpio::GPIOC, pac::TIM2};

    #[shared]
    struct Shared { ticks: u32 }

    #[local]
    struct Local { led: stm32f4xx_hal::gpio::Pin<'C', 13> }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local, init::Monotonics) {
        (Shared { ticks: 0 }, Local { led: cx.device.GPIOC.pc13.into() },
         init::Monotonics())
    }

    #[task(binds = TIM2, priority = 2, shared = [ticks])]
    fn on_timer(mut cx: on_timer::Context) {
        cx.shared.ticks.lock(|t| *t += 1); // preempts priority-1 tasks
    }

    #[task(priority = 1, shared = [ticks], local = [led])]
    fn report(mut cx: report::Context) {
        let n = cx.shared.ticks.lock(|t| *t);
        cx.local.led.set_state(n % 2 == 0).ok();
    }
}
```

**Try it:** raise `report` to `priority = 2` and read the RTIC error
about equal-priority shared access; lower it again to see the lock
disappear when priorities differ.
**Gotcha:** keep `#[task]` bodies short and never block on a shared lock
across a long computation — every tick of latency is measurable on real
hardware.
**Checkpoint:** RTIC vs Embassy in one line? *(Answers: RTIC = preemptive interrupt priorities with static locks; Embassy = cooperative async state machines.)*

### 18.6 `heapless` Fixed-Capacity Collections

**Idea:** `heapless::Vec<T, N>` stores up to `N` elements inline in the
struct itself — no allocator, no fragmentation, deterministic memory
use. `push` returns `Result<(), T>`: on a full vec it hands the value
back instead of panicking or reallocating. `heapless::String<N>`,
`Deque<T, N>` and `IndexMap<K, V, N>` follow the same rule. Size `N`
from the worst-case message you can actually receive.

<!-- SNIP:FRAG — needs heapless = "0.8" -->
```rust
// Cargo.toml: heapless = "0.8"
use heapless::{String, Vec};

fn collect_frame(bytes: &[u8]) -> Result<Vec<u8, 64>, usize> {
    let mut buf: Vec<u8, 64> = Vec::new();
    for &b in bytes {
        buf.push(b).map_err(|returned| usize::from(returned))?;
    }
    Ok(buf)
}

fn label(id: u16) -> String<32> {
    let mut s = String::new();
    // push_str returns Result<(), &str> when capacity is exceeded
    let _ = s.push_str("sensor/");
    let _ = core::fmt::write(&mut s, format_args!("{id}"));
    s
}

fn main() {
    let ok = collect_frame(&[1, 2, 3]).unwrap();
    assert_eq!(ok.len(), 3);
    assert_eq!(collect_frame(&[7u8; 65]), Err(7)); // byte handed back
    println!("{}", label(42));
}
```

**Try it:** change the capacity to `[u8; 64]`-sized packets and feed 65
bytes; confirm `Err(7)` is the *rejected* element, not a panic.
**Gotcha:** `heapless` types are `Copy`-free and can be large — putting
a `Vec<u8, 1024>` on a small Cortex-M stack hurts; prefer `static`
or `#[local]` in RTIC.
**Checkpoint:** What does `Vec<u8, 64>::push` return on a full buffer? *(Answers: `Err(value)` — the original element is returned to the caller.)*

### 18.7 `defmt` Deferred Formatting

**Idea:** `defmt` keeps logging tiny on the MCU by *not* formatting
strings on-device. `defmt::info!("adc={=u16}", raw)` puts the format
string in the ELF and sends only the integer arguments over RTT;
`probe-rs` on the host reads the ELF and renders the line. That saves
flash and cycles compared to `core::fmt`/`heapless::String`, and loses
the ability to log where no host decoder is attached.

<!-- SNIP:FRAG — needs defmt + defmt-rtt + probe-rs -->
```rust
// Cargo.toml: defmt = "0.3", defmt-rtt = "0.4"
#![no_std]
use defmt::Format;

#[derive(Format)]
struct Sample { channel: u8, millivolts: u16 }

fn report(s: &Sample) {
    defmt::info!("adc ch={=u8} mv={=u16}", s.channel, s.millivolts);
    defmt::debug!("frame={:?}", s); // {:?} uses derived defmt::Format
    if s.millivolts > 3300 {
        defmt::warn!("overvoltage on ch={=u8}", s.channel);
    }
    defmt::assert!(s.channel < 8, "bad ADC channel");
}

fn main() {
    report(&Sample { channel: 2, millivolts: 3310 });
}
```

**Try it:** build with `probe-rs run --chip <CHIP> target/.../firmware.elf`
and verify the decoded line appears in the RTT terminal; strip the ELF
and watch formatting fail.
**Gotcha:** `defmt` format specifiers are not `core::fmt` (`{=u16}`,
`{:=?}`, `{:?}`) and capture syntax like `{x}` is unsupported; enable
the `defmt` feature on dependency crates to log their types.
**Checkpoint:** Why is `defmt::info!` smaller than on-device formatting? *(Answers: format string stays in ELF; only raw args go over the wire.)*

### 18.8 Cross-Compile + `probe-rs` Flash-and-Log Loop

**Idea:** the host compiles for the target triple, `probe-rs` flashes
the ELF over SWD and opens RTT/defmt in one command. Pick the triple
and `--chip` from *your* board (here `thumbv7em-none-eabihf` +
`STM32F407VGTx` as a concrete example), then iterate build → flash →
read log. Keep `.cargo/config.toml` with the target so plain
`cargo build` cross-compiles.

```powershell
rustup target add thumbv7em-none-eabihf
cargo install probe-rs-tools
cargo build --release --target thumbv7em-none-eabihf
probe-rs run --chip STM32F407VGTx target/thumbv7em-none-eabihf/release/firmware.elf
# .cargo/config.toml:
# [build]
# target = "thumbv7em-none-eabihf"
# [target.thumbv7em-none-eabihf]
# runner = "probe-rs run --chip STM32F407VGTx"
# then: cargo run --release
```

**Try it:** put `runner` in `.cargo/config.toml`, run `cargo run
--release`, and confirm one `defmt::info!` line plus a blinking LED
with no manual flash command.
**Gotcha:** `thumbv7em-none-eabihf` needs a hard-float MCU (FPU); for
Cortex-M0/M0+ use `thumbv6m-none-eabi`, and for M3/M4 without FPU use
`thumbv7m-none-eabi`.
**Checkpoint:** What do you need in `.cargo/config.toml` so `cargo run`
flashes the board? *(Answers: `[build] target` plus a `[target.<triple>] runner` invoking `probe-rs run --chip <chip>`.)*

### 18.9 `mmap` Deep: Full Unsafe Invariant

**Idea:** `memmap2::Mmap::map(&file)` is `unsafe` because a `&[u8]`
slice normally promises the bytes stay valid and unchanged for its
whole lifetime. A file can be truncated or rewritten by another
process, or by you, while the mapping exists — on Unix that yields
`SIGBUS` or UB, not a Rust error. The invariant you must uphold:
**no other writer mutates or truncates the file for the entire lifetime
of the `Mmap`**, and do not write through a shared `Mmap` at all; for
writes use `MmapMut` + `flush()` / `flush_range()`.

<!-- SNIP:FRAG — needs memmap2 = "0.9"; read side companion-verified in companions/async-web (count_err_triples test), MmapMut write side below NOT executed -->
```rust
// Cargo.toml: memmap2 = "0.9"
use memmap2::{Mmap, MmapMut};
use std::fs::{File, OpenOptions};

fn count_marker(path: &str, needle: &[u8]) -> std::io::Result<usize> {
    let file = File::open(path)?;
    // SAFETY: path is opened read-only and this process never writes to
    // or truncates it; callers guarantee no external writer mutates the
    // file while `map` is alive (else SIGBUS / UB on Unix).
    let map: Mmap = unsafe { Mmap::map(&file)? };
    Ok(map.windows(needle.len()).filter(|w| w == needle).count())
}

fn patch_first_byte(path: &str, value: u8) -> std::io::Result<()> {
    let file = OpenOptions::new().read(true).write(true).open(path)?;
    // SAFETY: exclusive logical ownership of the file for the map's
    // lifetime; no other handle truncates or writes during this scope.
    let mut map: MmapMut = unsafe { MmapMut::map_mut(&file)? };
    if let Some(first) = map.first_mut() {
        *first = value;
    }
    map.flush()?; // dirty pages are persisted explicitly
    Ok(())
}

fn main() -> std::io::Result<()> {
    println!("{}", count_marker("big.log", b"ERR")?);
    patch_first_byte("scratch.bin", 0xAA)?;
    Ok(())
}
```

**Try it:** benchmark `count_marker` against `BufReader` (12.8) on a
100 MB log; then truncate the file in another shell while a slow scan
runs and observe the crash the invariant was protecting against.
**Gotcha:** `Mmap` length is the file length *at map time*; a growing
file isn't visible in the existing slice, and a shrinking file breaks
the slice's validity. Keep the `File` handle alive only as long as
needed — the mapping itself holds the underlying reference.
**Checkpoint:** State the `unsafe` invariant for `Mmap::map` in one
sentence. *(Answers: the mapped file must not be mutated or truncated by anyone for the lifetime of the mapping, or the `&[u8]` becomes invalid.)*

### 18.10 Signal Handling (Unix `signal-hook` + Windows Note)

**Idea:** a long-running process turns SIGINT/SIGTERM into a cooperative
shutdown flag: install a handler that only sets an `AtomicBool`, and let
the main loop check it between units of work. Signal handlers must be
async-signal-safe — no locks, no allocation, no `println!` — so the
crate's `flag::register` (or `iterator::Signals`) does the unsafe POSIX
plumbing for you. On Windows there is no POSIX signal model: use
`ctrlc` or `std::os::windows::io` with `SetConsoleCtrlHandler` behind
`#[cfg(windows)]`.

<!-- SNIP:FRAG — needs signal-hook (Unix) -->
```rust
// Cargo.toml: signal-hook = "0.3"   (Unix only)
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

fn run_until_signal() -> std::io::Result<()> {
    let stop = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    {
        signal_hook::flag::register(
            signal_hook::consts::SIGTERM, Arc::clone(&stop)
        )?;
        signal_hook::flag::register(
            signal_hook::consts::SIGINT, Arc::clone(&stop)
        )?;
    }
    #[cfg(windows)]
    {
        // no SIGTERM on Windows: use ctrlc::set_handler(move || {
        //     stop.store(true, Ordering::Release);
        // }) or SetConsoleCtrlHandler from windows-sys.
    }
    while !stop.load(Ordering::Acquire) {
        // do one bounded chunk of work
        std::thread::sleep(Duration::from_millis(100));
    }
    println!("shutdown clean");
    Ok(())
}

fn main() { run_until_signal().unwrap(); }
```

**Try it:** run the binary, send `kill -TERM <pid>` (or Ctrl-C), and
verify the loop exits on its own rather than being killed mid-write.
**Gotcha:** `#[cfg(unix)]` around the registration is mandatory on this
Windows host; `signal-hook` won't compile for Windows targets.
**Checkpoint:** Why must a signal handler only flip an atomic? *(Answers: it can interrupt arbitrary code, so allocation or locking inside it can deadlock or corrupt state.)*

### 18.11 Memory Layout: `repr(C)` and `repr(transparent)`

**Idea:** Rust's default `#[repr(Rust)]` gives **no** field-order or
padding guarantee — the compiler may reorder fields. `#[repr(C)]`
fixes field order and C ABI layout (padding still inserted for
alignment), so it is required at FFI boundaries and when reading a
packed hardware register block or wire struct. `#[repr(transparent)]`
guarantees a single non-ZST field has the exact same size and alignment
as the wrapper — the zero-cost newtype for registers, units and handle
types. `core::mem::{size_of, align_of, offset_of}` work in `no_std`
too.

<!-- SNIP:OK -->
```rust
use core::mem::{align_of, offset_of, size_of};

#[repr(C)]
struct PacketHeader {
    kind: u8,     // offset 0
    len: u16,     // offset 2 (aligned to 2, 1 pad byte at offset 1)
    flags: u32,   // offset 4
}

#[repr(transparent)]
struct Register(u32);

fn main() {
    println!("Header: size={} align={}", size_of::<PacketHeader>(),
             align_of::<PacketHeader>());
    println!("offsets: kind={} len={} flags={}",
             offset_of!(PacketHeader, kind),
             offset_of!(PacketHeader, len),
             offset_of!(PacketHeader, flags));
    println!("Register: size={} align={} (u32: {} / {})",
             size_of::<Register>(), align_of::<Register>(),
             size_of::<u32>(), align_of::<u32>());
    assert_eq!(size_of::<Register>(), size_of::<u32>());
}
```

**Try it:** remove `#[repr(C)]`, print the offsets again, and see they
are no longer promised (often reordered); then add `#[repr(packed)]`
and measure the size drop plus the unaligned-read cost.
**Gotcha:** taking a reference to a `#[repr(packed)]` field is UB-ish
in practice (E0793 on unaligned refs) — copy with `.read_unaligned()`
instead; `offset_of!` is stable and const-evaluable.
**Checkpoint:** Wrapper around `u32` that must have identical layout —
which repr? *(Answers: `#[repr(transparent)]`.)*

### 18.12 Allocator Awareness (and the Unstable `Allocator` Trait)

**Idea:** `alloc` types call `core::alloc::GlobalAlloc` through
`#[global_allocator]` — a global hook you can replace to count bytes,
use a pool, or point at external SRAM on an MCU. `Layout` describes
size and alignment; `alloc`/`dealloc` must honor both, and returning
null on failure is how OOM is reported. The *newer* `core::alloc::Allocator`
trait (RFC 2116, `allocator_api`) lets containers take an allocator as a
generic parameter, but it is **unstable on stable rustc 1.100.1** — read
it, don't ship it on stable.

<!-- SNIP:OK -->
```rust
// Concept map (reading only — no GlobalAlloc impl in this snippet):
//   core::alloc::{GlobalAlloc, Layout}         <- stable traits/types
//   #[global_allocator] static A: MyAlloc;      <- stable global hook
//   alloc::alloc::{alloc, dealloc, handle_alloc_error}
//   core::alloc::Allocator                     <- UNSTABLE on stable:
//      requires #![feature(allocator_api)] on nightly; lets Vec<T, A>
//      carry a per-container allocator instead of one global one.
//   On no_std: `extern crate alloc;` + one `#[global_allocator]`, or
//   no alloc at all and fixed-capacity heapless types (18.6).
fn allocator_notes() -> [&'static str; 3] {
    ["GlobalAlloc + #[global_allocator]: stable global hook",
     "Layout: size + align; dealloc must match the Layout used",
     "core::alloc::Allocator: nightly-only (#![feature(allocator_api)])"]
}
fn main() { for n in allocator_notes() { println!("{n}"); } }
```

**Try it:** on a host binary, add `#[global_allocator]` with a counting
`std::alloc::System` wrapper and print total allocated bytes at exit;
compare with `heapless` (no global allocator touched at all).

<!-- SNIP:FRAG — needs nightly for core::alloc::Allocator (#![feature(allocator_api)]) -->
```rust
#![feature(allocator_api)] // nightly only; do not put in a stable crate
use core::alloc::{AllocError, Allocator, Layout};
use core::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};

static BYTES: AtomicUsize = AtomicUsize::new(0);

struct Counting<A>(A);

unsafe impl<A: Allocator> Allocator for Counting<A> {
    fn allocate(&self, layout: Layout)
        -> Result<NonNull<[u8]>, AllocError>
    {
        let block = self.0.allocate(layout)?;
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        Ok(block)
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        BYTES.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { self.0.deallocate(ptr, layout) }
    }
}

// Reading sketch: `Vec<u8, Counting<std::alloc::System>>` would carry
// this allocator per container — that API is nightly-only on 1.100.1.
// On stable, wrap `std::alloc::System` in a `GlobalAlloc` impl with
// `#[global_allocator]` instead (one global counter, no generic param).
fn main() {
    println!("counted bytes: {}", BYTES.load(Ordering::Relaxed));
}
```

**Gotcha:** a custom allocator that calls `format!` or `Vec` inside
`alloc` recurses infinitely; use raw pointers and atomics only. On
bare metal, `alloc` also needs `#[alloc_error_handler]` or the
`alloc-error-handler` configuration of your runtime crate.
**Checkpoint:** Can a stable 1.100.1 crate use `Vec<T, MyAllocator>`? *(Answers: no — `core::alloc::Allocator` needs `#![feature(allocator_api)]` on nightly; `#[global_allocator]`/`GlobalAlloc` is the stable option.)*

---

**Unit 18 done-check:** `core`/`alloc`/`std` boundary explained,
`#![no_std]` crate + panic handler shaped, HAL traits tested with mocks,
Embassy and RTIC task models distinguished, fixed-capacity + deferred
logging understood, cross-compile loop run, `mmap` invariants stated,
signals handled with a flag, layouts measured, allocator stability
checked. → [Lesson index](../LESSONS.md)

**Next:** [`LESSONS.md` (lesson index)](../LESSONS.md) ·
Reference: [`LIBRARIES.md` §16 (embedded & no_std)](../LIBRARIES.md) ·
[`LIBRARIES.md` §10 (filesystem, OS & processes)](../LIBRARIES.md) ·
previous: [Unit 15 — Graduation](u15-graduation.md)
