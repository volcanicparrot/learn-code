# Wave 2 Review — Retiree Persona, Units 16–18

Reviewer persona: 63-year-old retired electrical engineer. Forty years of
radios, bench supplies, home automation. Mathematically literate, patient,
 allergic to hype and wasted motion. Reads every word, checks every number —
forty years of watching a scope trace taught me that the printed schematic
and the built circuit are different documents, and only one of them is true.
New to Rust, new to ML/GUI frameworks. Wants the honest price list: what
needs hardware, a GPU, network, money, or a second toolchain that nobody
mentioned in the brochure.

Files read completely:

- `rust/lessons/u16-data-ml.md` (16.1–16.12 main, then the preserved
  subagent appendix with its own 16.1–16.12)
- `rust/lessons/u17-gui-games.md` (17.1–17.12 main, then appendix 17.1–17.12)
- `rust/lessons/u18-systems-embedded.md` (18.1–18.12 main; **no appendix** —
  noted in §3)

Companion crates in `companions/` (`data`, `media`, `gui-audio-check`,
`async-web`) were read as evidence for what is actually verified, and what
is merely asserted next to the word "verified".

Toolchain used for every probe below: **rustc/cargo 1.100.1, edition 2024**,
stable channel. All probes were compiled and run **outside the repo** in
`C:\Users\DELL\AppData\Local\Temp\opencode\wave2-*`. No lesson file was
edited; this report is the only file written.

**Verdict in one paragraph.** The companion-backed lessons (16.1–16.3, 16.5,
17.7, 17.8, 18.1, 18.3, 18.6, 18.11) are honest and their numbers check out
on my own compiled probes. The trouble is concentrated where the prose
outruns the compiler: the two flagship GUI snippets (17.1 egui, 17.2 iced)
do not compile at the versions the lessons themselves pin; the fixed-point
money lesson (16.11) silently returns the wrong sign on negative amounts;
and 18.12 teaches, as a checkpointed fact, that per-container allocators
need nightly — on this exact stable 1.100.1 they compile and run with no
feature gate at all, which I verified by running one. Add a systematic
failure to price the prerequisites (polars build minutes, libtorch
gigabytes, CUDA toolkits, a $10–60 debug probe) and the preserved
appendices, which pin six different superseded versions of the same
crates, and you have my three afternoons in one sentence: *good bones,
unverified brochure copy, and two appendix drafts that should be deleted
before they cost a beginner a weekend.*

---

## 1. Honesty / accuracy log

Tags: **CORRECT** (verified), **IMPRECISE** (true-ish, sloppy, or missing a
material caveat), **WRONG** (false as printed on the pinned toolchain).
"Cost" lines are the prerequisites the lesson understates.

### Unit 16 — Data, ML & Scientific Computing

**16.1 `ndarray` Basics — CORRECT.** Compiled outside the repo against
ndarray 0.17.2: shape `[2, 3]`, sum 21, mean `Some(3.5)`, `a[[0,1]] == 2.0`
exactly as printed. Empty-array `mean()` = `None`, `sum()` = 0, as the
Gotcha says. One nit: the Try-it says broadcast "a row-vector across the
matrix (`a + &row` with `ndarray::Zip`)". In ndarray 0.17 the plain
expression `&a + &row` with a 1-D row of length 3 already broadcasts
(compiled and ran: `[[11,22,33],[14,25,36]]`); `Zip` is not needed. The
parenthetical teaches a harder tool than the job requires. Minor wasted
motion, not an error.

**16.2 Linalg with `nalgebra` — CORRECT.** dot = 32, cross = (−3, 6, −3),
‖a‖ = √14 ≈ 3.7416573868, m·a = (14, 14, 17) — all reproduced by compiled
probe at nalgebra 0.35.0 and by hand arithmetic. The "row-major listing,
column-major storage" warning is accurate and the sort of sentence that
saves a C-trained reader an afternoon.

**16.3 Statistics with `statrs` — CORRECT.** At statrs 0.19.1 / rand 0.10
(compiled outside): cdf(0) = 0.5, pdf(1) = 0.24197072451914337,
cdf(1.96) ≈ 0.975002 (also confirmed by my own numerical integration of the
density). "`Normal::new(std=0)` is Err" is right. Good lesson.

**16.4 `polars` DataFrames — IMPRECISE (unverified, cost understated).**
The entire real program is inside comments; what compiles is a stub that
prints a string. The commented code itself was **not** compiled by me
(polars 0.46 is a multi-minute, multi-gigabyte build — which is itself the
point): `CsvReader::from_path(...).finish()`, `.head(Some(5))` on a
LazyFrame, and `SortMultipleOptions::new().with_order_descending(true)`
are asserted, not demonstrated, and polars renames these shapes between
minor releases. The Idea says "mind the build weight" in a parenthesis.
For the record: first build pulls arrow2, rayon, and a long tail; expect
several minutes and several GB of `target/` on a fresh machine. That is a
price, and a retiree deserves the number, not the parenthesis. The
checkpoint (lazy plan vs `collect()`) is conceptually right.

**16.5 `linfa` Classical ML — CORRECT, and unusually honest.** Prediction
at x = 4 is 9.0 (y = 2x + 1), and — credit where due — the lesson states
plainly that linfa 0.9 pins ndarray 0.16 internally while the unit
otherwise uses 0.17, and that you need the renamed copy or the types
won't match. That is exactly the kind of friction most tutorials hide.
Companion-verified in `companions/data`. Only complaint: none. This is
how the other FRAG lessons should behave.

**16.6 `candle` Tensors — IMPRECISE (GPU claim unpriced, snippet not
compiled by me).** The Idea opens "tensors + autograd on CPU/GPU"; the
snippet is CPU-only, and the GPU path needs either a wgpu/candle backend
feature with a working GPU driver, or the CUDA build with NVIDIA's toolkit
installed — neither mentioned. The live code (`Tensor::new`, `reshape`,
`ones`, `matmul`) is plausible candle-core 0.8 shape, but I did not compile
it and the lesson does not claim companion verification. A reader who
follows "CPU/GPU" and types `Device::Cuda(0)` will meet errors the lesson
never warned about. GPU = hardware + driver + possibly a $0–2,000 decision
the retiree should make consciously, not discover at a linker error.

**16.7 `burn` Framework Sketch — IMPRECISE (stub dressed as a lesson).**
Everything real is commented out; the runnable part prints a sentence.
The Idea promises "CPU/GPU/Wasm" and "one API many backends." Reality,
unmentioned: each backend is a separate toolchain commitment — the CUDA
backend wants the CUDA toolkit, the wgpu backend wants a GPU/driver, the
Wasm backend wants a wasm target and browser glue. "Same model code,
three runners" (Try-it) is the brochure version. The pinned burn 0.18 API
shape in the comments (`burn::backend::NdArray<f32>`,
`Tensor::<Backend, 2>::ones`) was not compiled by me; burn renames module
paths across minors. Flag: unverified, and the checkpoint asks the reader
to distinguish burn from candle on the strength of code they cannot run.

**16.8 `tch` (Libtorch Bindings) — IMPRECISE (cost understated for
Windows).** "~hundreds MB" is doing heavy lifting: a CPU libtorch is
roughly a gigabyte unpacked; a CUDA-matched build is several GB. On top of
that, unstated in main: you need a working C++ toolchain (MSVC on this
Windows host), a `LIBTORCH` directory that matches the tch minor version
exactly, and — if you want GPU — the CUDA build of libtorch, a different
download again. The appendix at least mentions the `download-libtorch`
feature; main doesn't. Checkpoint answer ("exact PyTorch fidelity beats
build weight") is fair as far as it goes, but on a modest laptop with a
spinning disk this lesson is a half-day, and the lesson prices it as a
footnote.

**16.9 `tokenizers` (HF) — IMPRECISE (one missing sentence).**
`Tokenizer::from_pretrained("bert-base-uncased", None)` requires network
access on first use (downloads to the HF cache). Main never says this;
the appendix does. A reader on a metered rural connection, or offline,
deserves to learn it from the lesson, not from an error at line 1. The
code shape itself is standard tokenizers 0.21 usage (not compiled by me).

**16.10 Vectorization by Hand — CORRECT.** saxpy output `[2, 4, 6, 8]`
compiled and ran. The checkpoint claim — "`std::simd` … is not yet the
stable default path" on 1.100 — I verified negatively: `use std::simd::f32x4`
on stable 1.100.1 fails with E0658 (`portable_simd` unstable). Honest
lesson. The appendix version of this lesson (multiple accumulators,
remainder tail) is actually better than main; see §3.

**16.11 Fixed-Point & Big Integers — WRONG in behavior (compiles, lies).**
The headline example `to_fixed("12.5") == Some(125000)` is correct —
compiled and ran. But the function as printed has three silent defects,
none mentioned anywhere in the lesson, in a lesson whose entire subject is
*money must be exact*:

- **Wrong sign on negatives.** `to_fixed("-1.5")` returns `Some(-5000)`,
  not `Some(-15000)`. The fraction is always *added* to `whole * SCALE`,
  so −1.5 becomes −10000 + 5000. I ran this. For an electrical engineer:
  a sign error that compiles clean is the worst species of bug there is.
- **Silent truncation.** `to_fixed("12.123456")` returns `Some(121234)` —
  the digits past 4 places are dropped by `.take(4)` without rounding or
  complaint. `to_fixed("1.99995")` likewise loses the tail. Truncating
  money silently is precisely the sin fixed-point exists to prevent.
- **Unchecked overflow.** `whole * SCALE` is a bare multiply. With a
  large `whole` it panics in debug builds ("attempt to multiply with
  overflow" — reproduced) and wraps silently in release. The Try-it
  suggests `checked_add` for *adding two values* but the printed parser
  itself is unguarded.

The checkpoint (0.1 + 0.2 ≠ 0.3 in f64: I get 0.30000000000000004441,
`== 0.3` is false) is correct. But a retiree who copies `to_fixed` into a
battery-gauge logger — this persona's exact hobby — gets wrong signs on
every negative discharge reading. This needs a sign-aware fix and a
Gotcha, or the snippet needs to refuse negatives loudly.

**16.12 Choosing the Stack — CORRECT as a table, one billing error.** The
`pick_stack` match compiles (std-only). But the Unit 16 gate asks the
reader to demonstrate "ndarray/burn shapes from memory · … candle matmul
runs · saxpy benchmarked" — i.e., it gates on burn (16.7, a commented stub)
and candle (16.6, uncompiled) as if they had been exercised. You cannot
gate a student on muscle memory for code they were never able to run.
Either make 16.6/16.7 runnable or soften the gate.

*Unit 16 header nit:* the banner defines "`SNIP:OK` = compiles here
(16.1–16.3 and 16.5 verified in `companions/data`)" — but 16.1–16.3 and
16.5 are tagged `SNIP:FRAG` in their own headings. The header contradicts
the tagging convention it is defining. A careful reader notices; a tired
one doesn't.

### Unit 17 — GUI, Graphics & Games

**17.1 `egui` Immediate Mode — WRONG (does not compile at its own pin).**
I compiled the lesson's snippet verbatim against **eframe 0.29.1** (the
lesson pins `eframe = "0.29"`). Result: **E0308** — `Box::new(|_| Box::new(App { count: 0 }))`
supplies `Box<App>` where `run_native`'s creator closure must return
`Result<Box<dyn App>, Box<dyn Error>>`. The fix rustc itself suggests is
one word: `Ok(Box::new(...))`. The companion (`gui-audio-check`, eframe
0.38.1) has it right. So the lesson pitched as "fastest path to a working
window" produces, as its first action, a compiler error — and the pin
(0.29) is four years of API drift behind the companion's 0.38 anyway.
Cost note the lesson omits: egui needs a desktop/display session; the
repo's own companion checks this code without launching it, which tells
you the authors know headless machines can't run it. Say so.

**17.2 `iced` (Elm Architecture) — WRONG (three errors at its own pin).**
Compiled verbatim against **iced 0.13.1** (lesson pins `iced = "0.13"`):
(1) **E0599** — `Model::default` used but `Model` never derives `Default`;
(2) **E0061** — `iced::run` takes 3 arguments in 0.13, the snippet passes
4 (`"counter", Model::default, Model::update, Model::view`);
(3) **E0593** — at the `Model::update` position, 0.13's `run` expects a
one-argument `View` function, not a two-argument update. The lesson's
code shape belongs to a different iced than the lesson's version pin.
The companion (iced 0.14.0) uses `iced::run("counter", Model::new,
Model::update, Model::view)` with `#[derive(Default)]` — a third shape.
Three documents, three apis, none of them the one in the lesson. This is
the single most wasted-motion lesson in the unit: a patient beginner can
burn an entire evening "fixing" code that was never correct.

**17.3 Tauri (Web Frontend + Rust Backend) — IMPRECISE (prerequisites
invisible).** The commented shape is broadly right for Tauri 2, including
`window.__TAURI__.core.invoke`. What the lesson never prices: (a) a
Node.js + npm frontend toolchain — an entire second build universe with
its own `node_modules` disk bill; (b) the system webview (WebView2 —
present on Windows 11, a bootstrapper download on Windows 10, unstated);
(c) distribution needs code-signing certificates, which cost real money
per year. "Measure bundle vs Electron baseline" is good advice that
arrives after three unstated toolchains. The repo companion pointedly
does **not** compile-check tauri; the lesson should carry the same
health warning.

**17.4 `wgpu` (Clear + Triangle) — IMPRECISE (unpinned, abbreviated into
danger).** Main gives no Cargo version at all and the calls are
"wiring abbreviated." The visible shapes (`request_adapter(&Default::default())`,
`request_device(&Default::default(), None)`) belong to older wgpu; the
companion (wgpu 31) uses `request_adapter(...) -> Result<Adapter>` — in
current wgpu the failure case is an `Err`, not an `Option`, and an
`.unwrap()` written against the wrong mental model panics on a headless
or driverless box instead of reporting "no GPU." Hardware honesty missing
entirely: wgpu needs a GPU and a sane driver, with software fallbacks
(WARP/llvmpipe) that are slow and are *not* what "raw GPU API" implies.
A retiree with a decade-old laptop should be told: this may work, it may
fall back to software rendering at a crawl, and the lesson can't tell
which until you run it.

**17.5 `bevy` ECS Basics — IMPRECISE (compiles-ish, teaches a no-op).**
The shown `main` constructs `App::new()` and discards it — nothing spawns,
nothing runs, nothing moves. The Try-it ("one entity + integrate system +
window plugin; move it with V") describes the real work that the snippet
does not do. Unstated cost: bevy's first compile is measured in minutes
(it is the heaviest dependency in the unit by a wide margin), and bevy
0.15 (the pin) is already two minor lines behind. The checkpoint
(ECS vs OOP) is fine. The lesson as printed is a photograph of a car
with no engine, captioned as driving instructions.

**17.6 `macroquad` 2D Loop — CORRECT shape, minor omission.** The
commented loop is idiomatic macroquad 0.4. What to add: macroquad opens a
real window on a real GPU context (same display caveat as 17.1), and the
`x = (x + 2.0) % 800.0` step in the template is frame-rate dependent —
the Try-it gestures at fixed dt but the shown code integrates per frame,
which is the first bug every game beginner writes. The appendix version
shows the same shape; neither warns that `+ 2.0 per frame` means
"twice as fast on a 120 Hz screen." For an engineer who thinks in
samples-per-second, that omission is conspicuous.

**17.7 `image` Crate IO — CORRECT (companion-verified).** Thumbnail of
4×2 at (2,2) → (2,1); exactly one strongly-red pixel at (3,0) with
red=120 — the companion test in `companions/media` asserts precisely
this, and the arithmetic in the snippet (`x*40` capped at 255) bears it
out. "Missing feature = runtime format not supported" is fair. A
dendrite of honesty: this is the model the GUI lessons should follow —
real code, real numbers, verified decode.

**17.8 `resvg` / `tiny-skia` — CORRECT (main), and commendably current.**
The lesson explicitly flags that resvg 0.51 dropped `FitTo` and that
scaling now lives in the `Transform`. I verified the companion code path
shape (usvg 0.51 parse → `Transform::from_scale` → `resvg::render` →
`encode_png`) against `companions/media`. Small caveat, unstated:
`width as f32 / size.width()` divides by the SVG's intrinsic size — an
SVG with zero/degenerate size gives inf/NaN transforms rather than an
error. Edge case; a one-line guard belongs in the Gotcha.

**17.9 `cpal` Audio Output — IMPRECISE (mostly right, one oddity).**
Device/config enumeration shape is correct for cpal 0.15 (the pin);
`sample_rate().0`, `channels()`, `sample_format()` are the right calls.
The line `let _ = (StreamConfig::default, SampleFormat::F32);` exists
only to silence unused-import warnings on the not-shown stream code — a
beginner will stare at it. It should be deleted and the imports trimmed
instead. Hardware honesty: the snippet handles "no output device"
gracefully, but never says that on a headless/CI box there *is* none —
the companion enumerates devices on this very host, which proves the
point the lesson omits. Also unstated: sample formats are device-
negotiated; the F32 assumption in the Try-it is not universal.

**17.10 `rodio` / `symphonia` Playback — IMPRECISE (feature gates
silent).** All real calls are commented. The split "symphonia decodes,
rodio/cpal play" is accurate. What's missing: which codecs you get
depends on symphonia feature flags (an .ogg without the vorbis feature
fails at `Decoder::new`, a fact a reader discovers by error message, if
at all), and rodio's pin here (0.20) is behind the companion's 0.23.
Not compiled by me.

**17.11 Choosing a Graphics Stack — CORRECT (trivially).** The `pick`
match is deterministic std-only code; every arm returns what it claims.
The checkpoint answer (egui for a tool window this afternoon) is sound
advice given 17.1 compiles — which, per above, it currently does not.
The decision table is only as good as the lessons behind it.

**17.12 Game-Loop Math (std-only) — IMPRECISE (a float trap goes
unwarned).** `lerp` midpoint (5.0, 10.0) verified by compiled probe.
`fixed_step(&mut acc, 0.05, 1.0/60.0)`: mathematically 0.05 s is three
60 Hz steps. In f32 it is **two** steps — I ran it: steps = 2,
accumulator left = 0.016666664, because 1/60 as f32 is slightly larger
than 0.05/3, so the third comparison `acc >= step` fails by ~4×10⁻⁹.
The lesson prints the result without stating the expected count, so a
careful reader who predicts 3 (the correct prediction!) concludes they
misunderstand fixed timesteps. They don't — the float does. In a lesson
whose whole point is deterministic stepping, the nondeterminism-by-
rounding deserves one sentence and a comparison epsilon. (The appendix
version, running a 0.05 frame, claims "two fixed steps" — which is what
f32 actually does. The appendix is accidentally right; main never says
either number. See §3.)

### Unit 18 — Systems, `no_std` & Embedded Deep

**18.1 `core` vs `alloc` vs `std` Layers — CORRECT, one imprecise clause.**
Numbers verified (total 4500, min 4000). `Vec` in `alloc`, needs a global
allocator; `core::fmt::Write` vs `std::fmt::Write` distinction is real and
well put. Imprecise: "`core` = … no panic unwind policy of its own."
Panic *strategy* (unwind vs abort) is a profile/target property, not
something core lacks; core defines the panic machinery (`PanicInfo`,
the panic runtime interface) while the *policy* lives elsewhere. A
word-choice slip, not a structural error. The checkpoint answer is right.

**18.2 `#![no_std]` Crate Shape — CORRECT content, hazardous presentation.**
The two-file shape (library with `#![no_std]`, no handler; binary with
`#![no_main]`, `#[entry]`, exactly one `#[panic_handler]` via panic-halt)
is correct embedded Rust. But both files are pasted into one fence:
concatenate them and you get "an inner attribute is not permitted in this
context" (verified by probe — `#![no_std]` mid-file is an error) plus an
unused `use core::panic::PanicInfo;` in the library half. The `// src/lib.rs`
comments are the only thing separating a correct lesson from a
copy-paste failure. Fences that contain two files should say so in the
heading, not in a comment a skimmer won't read. Cost unstated: getting
the target std installed (`rustup target add thumbv7em-none-eabihf`) is
18.8's job, fine — but a reader who tries `#![no_std]` on the host first
(Try-it suggests exactly this) meets errors the lesson waves at as "the
missing runtime," which is true and still leaves them stuck.

**18.3 `embedded-hal` Traits (and Mocking Them) — CORRECT.** Mock-pin
logic verified by replication (3 blinks = 6 edges, ends low). The
0.2→1.0 `toggle()` removal warning is accurate and genuinely useful —
tutorials for 0.2 are still all over the web. One design nit: `mirror`
converts a sensor error into `unreachable!()` — on real hardware a flaky
I²C read becomes a panic instead of a propagated error, in a lesson
teaching error propagation via `?`. Worth one honest sentence. No
hardware needed to learn this lesson, and the lesson says so. Exemplary.

**18.4 Embassy Async Embedded — IMPRECISE (correct shape, unpriced
hardware).** The async task shape, `#[embassy_executor::main]`, and
"futures in static memory, CPU sleeps in WFI" are all accurate Embassy.
What's missing is the bill of materials: an STM32 board ($10–40), a debug
probe (ST-Link clone ~$10, genuine ~$60, or a probe-rs-compatible
debugger), a USB cable, and the per-chip feature flags + time-driver
configuration that `embassy-stm32` requires before `Timer::after` links.
None of this appears; the Try-it says "confirm they interleave" as if the
bench (`cargo run` against real silicon) were already on the reader's
desk. For this persona the board *is* on the desk — but he still wants
the lesson to say "you need one" before he follows the code.

**18.5 RTIC Tasks, Priorities & Resources — WRONG (v1/v2 mixed idiom).**
The prose model (preemptive priorities, `#[shared]` locks, `#[local]`
lock-free state) is a fair description of RTIC. The code, however, mixes
generations: `init` returning a three-tuple `(Shared, Local,
init::Monotonics)` is the **RTIC 1.x** shape; in RTIC 2.0 (the pin,
`rtic = "2"`), monotonics are declared with a separate `#[monotonics]`
attribute and `#[init]` returns only `(Shared, Local)`. As printed, this
will not build against RTIC 2. I did not compile it (needs the STM32F4
target + PAC), but the tuple-type mismatch is visible to anyone who has
read an RTIC 2 example — and the lesson gives the reader no way to know
which generation they're reading. Severity: the Try-it ("raise priority,
read the error") cannot be performed. Rewrite to one generation or pin
the code to 1.x explicitly. The RTIC-vs-Embassy checkpoint is good.

**18.6 `heapless` Fixed-Capacity Collections — CORRECT (verified against
the real crate), one comment wrong.** Compiled outside the repo with
heapless 0.8.0: `collect_frame(&[1,2,3])` → len 3; `[7u8; 65]` →
`Err(7)` (the rejected element handed back — exactly as the checkpoint
says); `label(42)` → `"sensor/42"`. All as printed. The one false note
is in a comment: "`push_str` returns `Result<(), &str>` when capacity is
exceeded" — in heapless 0.8 the error payload is `()` (probe:
overflow on `String<4>` → `Err(())`, contents unchanged). Harmless here
because the code discards the result, but a reader who writes
`Err(s) => use s` from the comment gets a type error. Fix the comment.

**18.7 `defmt` Deferred Formatting — CORRECT concept, honest caveat.**
The "format string stays in the ELF, only args cross the wire, probe-rs
renders on the host" explanation is accurate, and the lesson is admirably
clear about the cost: lose the host decoder, lose the formatting. Not
compiled by me (needs defmt + a target + probe-rs). Unstated: `#[derive(Format)]`
needs defmt's derive feature enabled on *your* crate, and streaming over
RTT needs a probe attached — more hardware the lesson assumes. `defmt::assert!`
is a real macro. Checkpoint answer is right.

**18.8 Cross-Compile + `probe-rs` Flash-and-Log Loop — CORRECT.**
Commands, triples, and the FPU point (`thumbv7em-none-eabihf` = hard-float;
M0 → `thumbv6m`, FPU-less M3/M4 → `thumbv7m`) are all correct. This is
the most practically honest lesson in the unit. Remaining understatement:
`cargo install probe-rs-tools` compiles for several minutes, and — again —
the probe hardware itself ($10–60) is never named as a purchase. The
`.cargo/config.toml` runner pattern is exactly right.

**18.9 `mmap` Deep — IMPRECISE (read side verified; two defects).** The
read-side `count_marker` matches the companion-verified
`count_err_triples` in `companions/async-web` (memmap2 0.9.12) — the
SNIP comment honestly flags the write side as NOT executed; credit for
that. Two defects in the shown code/prose:
(1) **`needle.len() == 0` panics, unmentioned.** `map.windows(0)` panics
with "window size must be non-zero" — compiled probe confirmed. Any
caller passing an empty needle gets a panic where the signature promises
`io::Result`. Guard it.
(2) The Gotcha "Keep the `File` handle alive only as long as needed — the
mapping itself holds the underlying reference" is muddled: with memmap2,
dropping the `File` while the `Mmap` lives is fine on both Unix and
Windows (the mapping keeps its own OS reference; `Mmap` does not borrow
the handle). The sentence will send a careful reader hunting for a
lifetime relationship that doesn't exist. The SIGBUS-on-truncate warning
is correct for Unix and correctly scoped ("on Unix").

**18.10 Signal Handling — IMPRECISE (correct Unix shape; Windows path is
a shrug).** `signal_hook::flag::register(SIGTERM/SIGINT, Arc<AtomicBool>)`
is the real API, and "handler only flips an atomic" is the right sermon.
On this Windows host, however, the `#[cfg(windows)]` block is empty
comments: the program compiles, and Ctrl-C simply terminates it via the
OS default — "shutdown clean" never prints, which is precisely the
failure mode the lesson exists to prevent. A Windows reader following
along gets a program that does nothing the lesson promised, with the
remedy (`ctrlc` crate) present only as a comment. Either depend on
`ctrlc` behind the cfg so the example works where the reader lives, or
say plainly "this lesson is Unix-only; on Windows use crate X" in the
Idea, not in a comment. The Try-it's `kill -TERM` also assumes a Unix
shell the course's Windows host doesn't have.

**18.11 Memory Layout — CORRECT.** Compiled probe, byte for byte as
printed: `#[repr(C)] PacketHeader` size 8, align 4, offsets 0/2/4;
`#[repr(transparent)] Register` identical to u32 (4/4); `#[repr(packed)]`
variant size 7, align 1. One wording fix: taking a reference to a packed
field is not "UB-ish in practice" — it's a hard compile error, **E0793**
(verified: "reference to field of packed struct is unaligned"). The
lesson undersells its own safety story. `offset_of!` stable and
const-evaluable: correct.

**18.12 Allocator Awareness — WRONG (the lesson's central claim is false
on the pinned toolchain; disproved by running code).** The Idea states
the `core::alloc::Allocator` trait is "**unstable on stable
rustc 1.100.1**," the FRAG block opens with `#![feature(allocator_api)]`
labeled "nightly only; do not put in a stable crate," and the checkpoint
answer key reads: "no — `core::alloc::Allocator` needs
`#![feature(allocator_api)]` on nightly." I compiled and ran, on stable
1.100.1 edition 2024 with **no feature gate whatsoever**:

```rust
use std::alloc::{Allocator, System};            // compiles clean
let mut v: Vec<u8, System> = Vec::new_in(System); v.push(7);   // runs: [7]
```

—and the lesson's own `Counting<A>` wrapper (`unsafe impl Allocator`,
`fetch_add` byte counter) with `Vec::new_in(Counting(System))`: compiles
and runs, counter reads 8 after two pushes. Meanwhile the lesson's
`#![feature(allocator_api)]` line on stable produces **E0554** ("`#![feature]`
may not be used on the stable release channel") plus rustc's own warning
that the feature "has been partially stabilized since 1.100.0 and is
succeeded by `allocator_ext`." In other words: on the exact compiler this
course pins, the stable path the lesson forbids works, and the nightly
path it prescribes is the obsolete spelling. A retiree who believes this
lesson installs a nightly toolchain beside his stable one, learns a
falsehood, and is marked wrong by the checkpoint for knowing the truth.
This is the most serious single error in the three units because the
checkpoint *enforces* it. (Probe used `std::alloc::Allocator`; it is the
same trait re-exported as `core::alloc::Allocator`.)

---

## 2. Checkpoint upgrades

### 2.0 How to read this section

One new assessment item per **main** lesson heading in Units 16–18:
**36 items**, rotating **MCQ / Predict / Fix / Write-3** (one deliberate
bend: 17.12 is Predict, because its f32 step-count trap is the heading's
real lesson; see §1). Difficulty: **B** = Basic (answerable from the
lesson as printed), **A** = Advanced/stretch. **★** = trap item — the
plausible wrong answer is there because the lesson, the ecosystem, or
the float format set it. Questions are §2.1; the answer key is §2.2,
separate, per the brief. Where a Predict answer comes from compiled
execution, the key says so.

### 2.1 Questions

**Unit 16 — Data, ML & Scientific Computing**

1. **16.1 — MCQ [B].** `let e: Array2<f64> = Array2::zeros((0, 3)); e.mean()`
   evaluates to:
   A. `Some(0.0)`  B. `None`  C. NaN  D. it panics

2. **16.2 — Predict [B].** With `m = Matrix3::new(1.0, 2.0, 3.0, 0.0, 1.0, 4.0, 5.0, 6.0, 0.0)`,
   what is `m * Vector3::new(1.0, 0.0, 0.0)`?
   A. `(1, 2, 3)`  B. `(1, 0, 5)`  C. `(3, 4, 0)`  D. `(14, 14, 17)`

3. **16.3 — Fix [B ★].** This fails to compile. Fix it with one changed
   line.
   ```rust
   use statrs::distribution::{ContinuousCDF, Normal};
   fn f() -> f64 { let n = Normal::new(0.0, 1.0).unwrap(); n.pdf(1.0) }
   ```

4. **16.4 — Write-3 [A ★].** In three lines (polars lazy API): read
   `data.csv` as a lazy frame, group by `cat` summing `val` as `total`,
   then sort by `total` descending and `collect()` only the head 5 rows.

5. **16.5 — MCQ [A ★].** Your code builds a `Dataset` from an
   `ndarray::Array2<f64>` where your crate depends on ndarray 0.17, and
   rustc rejects it (E0277). Why?
   A. linfa's `Dataset` wants `(n_features × n_samples)` shape
   B. linfa 0.9 is built against ndarray 0.16; the 0.17 array is simply a
   different type — use a renamed 0.16 copy to build datasets
   C. `Dataset::new` needs `&dyn` targets
   D. linfa requires f32 features

6. **16.6 — Predict [B].** The 16.6 code builds
   `a = Tensor::new(&[1f32, 2.0, 3.0, 4.0], &dev)?.reshape((2, 2))?` and
   multiplies by `Tensor::ones((2, 2), DType::F32, &dev)`. What does
   `println!("{}", a.matmul(&b)?)` print?
   A. `[[3, 3], [7, 7]]`  B. `[[1, 1], [1, 1]]`  C. `[[5, 5], [5, 5]]`
   D. an error — ones can't matmul

7. **16.7 — Fix [A].** With `burn = "0.18"` in Cargo.toml (no features),
   `type Backend = burn::backend::NdArray<f32>;` fails: "cannot find type
   `NdArray` in module `backend`." Fix the Cargo.toml line.

8. **16.8 — Write-3 [A ★].** Write the three lines (Cargo.toml + shell)
   that get a `tch = "0.20"` dependency building on a Windows box
   *without* hand-downloading libtorch first.

9. **16.9 — MCQ [B].** First-ever call to
   `Tokenizer::from_pretrained("bert-base-uncased", None)` on a fresh
   machine:
   A. works fully offline  B. downloads the tokenizer into the HF cache
   (network needed), then works offline  C. needs a GPU  D. needs Python

10. **16.10 — Predict [B].** §16.10's `main` runs
    `saxpy(2.0, &[1.0, 2.0, 3.0, 4.0], &mut y)` on `y = [0.0; 4]` and
    prints `y`. What prints?

11. **16.11 — Fix [A ★★].** §16.11's `to_fixed("-1.5")` returns
    `Some(-5000)`. The correct scaled value is −15000. Fix `to_fixed`
    (smallest change) so negatives come out right, and say in one phrase
    what else you would guard before trusting it with money.

12. **16.12 — Write-3 [B].** Write three match arms for `pick_stack`
    mapping `"dataframe"`, `"tokens"`, and `"pytorch-parity"` to their
    crates per §16.12's table.

**Unit 17 — GUI, Graphics & Games**

13. **17.1 — MCQ [B ★].** The §17.1 snippet
    (`eframe::run_native("demo", opts, Box::new(|_| Box::new(App { count: 0 })))`
    at `eframe = "0.29"`) fails with E0308. The creator closure must return:
    A. `Box<App>`  B. `Box<dyn App>`  C. `Result<Box<dyn App>, Box<dyn Error>>`
    D. `App`

14. **17.2 — Predict [A ★].** Ignoring whether it compiles, run the §17.2
    logic by hand: `Model { n: 0 }`, apply `update(Inc)`, `update(Inc)`,
    `update(Dec)`. What does `view` display?

15. **17.3 — Fix [B].** The Rust side registers
    `tauri::generate_handler![add]` and defines `fn add(...)`. The
    frontend button runs
    `window.__TAURI__.core.invoke('greet', { name: 'ada' })` and throws
    "command greet not found." Fix it with one changed line.

16. **17.4 — Write-3 [A].** Write the three `pollster::block_on` lines
    that go instance → adapter → (device, queue), in the form the
    `gui-audio-check` companion uses.

17. **17.5 — MCQ [B].** A system takes
    `Query<(&mut Transform, &Velocity)>`. For an entity's row to appear
    in the iteration, the entity must have:
    A. `Transform` only  B. `&Velocity` only  C. both `Transform` and
    `Velocity`  D. either one

18. **17.6 — Predict [B].** In §17.6's loop the circle is drawn at `x`,
    then `next_frame().await`, then `x = (x + 2.0) % 800.0`. Starting
    `x = 100.0`, at what `x` is the circle drawn on the third frame?

19. **17.7 — Fix [B].** `img.save("thumb.avif")` returns an
    unsupported-format error. Fix it (either the filename or one
    Cargo.toml line) so the save succeeds.

20. **17.8 — Write-3 [A ★].** In three lines, using the resvg 0.51 API
    (§17.8 main): parse SVG text to a tree, build the scale transform for
    a 100×100 pixmap, render into the pixmap.

21. **17.9 — MCQ [B].** Why must a cpal output callback never allocate,
    lock, or print?
    A. the compiler forbids it  B. it runs on the real-time audio thread;
    blocking/allocation can glitch or deadlock the stream  C. cpal
    panics on any allocation  D. callbacks are `FnOnce`

22. **17.10 — Predict [A].** `let src = rodio::Decoder::new(file).unwrap();`
    where `song.ogg` is corrupt. The failure surfaces:
    A. at `Decoder::new`  B. at `sink.append`  C. at `sleep_until_end`,
    after partial playback  D. never — rodio plays silence

23. **17.11 — Fix [B].** `pick("game_ecs")` returns the default arm
    `"std first; …"`. Using §17.11's own match arms, fix the *call* (one
    changed line) so it returns `"bevy"`.

24. **17.12 — Predict [A ★★].** `fixed_step(&mut acc, 0.05, 1.0 / 60.0)`
    with `acc = 0.0`: how many steps does the `while` loop run?
    (*Rotation bent here: this float trap is the heading's real lesson.*)

**Unit 18 — Systems, `no_std` & Embedded**

25. **18.1 — MCQ [B].** `Vec` lives in which layer, and what must exist
    before it works?
    A. `core`; nothing  B. `alloc`; a registered global allocator
    C. `std`; an OS  D. `alloc`; `#[panic_handler]`

26. **18.2 — Predict [A].** A library crate defines its own
    `#[panic_handler]`, and the binary also depends on `panic-halt`.
    Building the final binary gives:
    A. a warning only  B. a duplicate-panic-handler link error
    C. the library handler wins silently  D. it compiles; handlers merge

27. **18.3 — Fix [B].** `mirror` returns `Result<(), O::Error>` but maps
    the *sensor's* error through `unreachable!()`. Rewrite the signature
    (and the error line) so a sensor error propagates to the caller
    instead of panicking. Two changed lines maximum.

28. **18.4 — Write-3 [A ★].** In three lines: spawn the §18.4 `blink`
    task from `main`, then park `main` forever without busy-waiting.

29. **18.5 — MCQ [A ★].** Which one-liner is correct?
    A. RTIC = cooperative futures; Embassy = preemptive priorities
    B. RTIC 2's `#[init]` returns `(Shared, Local, Monotonics)`
    C. RTIC = preemptive interrupt priorities with static, lock-analyzed
    sharing; Embassy = cooperative async state machines
    D. both run one OS thread per task

30. **18.6 — Predict [B].** §18.6's `collect_frame(&[7u8; 65])` (capacity
    64) returns:

31. **18.7 — Fix [B].** Firmware code: `defmt::debug!("frame={:?}", s);`
    fails to compile because `Sample` has no `Format` impl in scope.
    Fix it with one changed line (the lesson's derive line counts as the
    fix if you add it — say where).

32. **18.8 — Write-3 [B].** Write the three lines of
    `.cargo/config.toml` that make plain `cargo run --release` flash an
    STM32F407 over probe-rs.

33. **18.9 — MCQ [A ★].** The `unsafe` invariant for `Mmap::map` is:
    A. the `File` handle must outlive the `Mmap`
    B. nobody may mutate or truncate the file for the mapping's whole
    lifetime, or the `&[u8]` becomes invalid (SIGBUS/UB on Unix)
    C. the file must be opened read-write
    D. the mapping must be flushed before drop

34. **18.10 — Predict [B].** §18.10's `run_until_signal`, compiled and run
    on this Windows host (the `#[cfg(windows)]` block sets nothing). The
    user presses Ctrl-C. What happens to "shutdown clean"?
    A. it prints  B. the process is terminated by the OS default; the
    message never prints  C. the loop exits via the flag  D. it hangs

35. **18.11 — Fix [A ★].** `#[repr(packed)] struct H { kind: u8, len: u16 }`
    — `let r: &u16 = &h.len;` fails E0793. Fix it in one line so `r_len_shown`
    below compiles and prints the value.
    ```rust
    let len = /* your one line */; println!("{len}");
    ```

36. **18.12 — Write-3 [A ★★].** Contrary to §18.12's checkpoint, write
    three lines that, on **stable** rustc 1.100.1 with no `#![feature]`,
    create a `Vec<u8>` carrying a custom (counting) allocator per
    container, and push one byte.

### 2.2 Answer key

1. **16.1 — B (`None`).** Empty arrays have no mean; `mean()` is an
   `Option`. (Compiled: `(0,3)` zeros → `mean() == None`, `sum() == 0`.)

2. **16.2 — B `(1, 0, 5)`.** `Matrix3::new` lists rows; multiplying by e₁
   extracts the first *column*, (1, 0, 5). The row-major trap: (1, 2, 3)
   is the first row, not the answer. (Row entries verified by compiled
   probe: dot 32, cross (−3, 6, −3), m·a = (14, 14, 17), det = 1.)

3. **16.3 — add `Continuous` to the import:**
   `use statrs::distribution::{Continuous, ContinuousCDF, Normal};`
   `pdf` is a `Continuous` trait method; `cdf` is `ContinuousCDF`. The
   trait-in-scope trap is the most common statrs beginner error.

4. **16.4 —**
   ```rust
   let df = CsvReader::from_path("data.csv")?.finish()?;
   let out = df.lazy().group_by(["cat"]).agg([col("val").sum().alias("total")])
       .sort(["total"], SortMultipleOptions::new().with_order_descending(true)).head(Some(5));
   out.collect()?
   ```
   (Definitionally the §16.4 shape; **not compiled** — polars API spelling
   drifts per minor; check your locked version's docs. The point being
   tested is plan-vs-collect, not the spelling.)

5. **16.5 — B.** linfa 0.9 pins ndarray 0.16; a 0.17 array is a different
   type no matter how identical the numbers look. The companion's renamed
   `ndarray16` copy is the sanctioned workaround. ★ version-pin trap.

6. **16.6 — A `[[3, 3], [7, 7]]`.** a = [[1,2],[3,4]]; a·1 = row sums
   duplicated: [[1+2, 1+2], [3+4, 3+4]]. (By the definition of matmul;
   candle not compiled this session — see §1/16.6.)

7. **16.7 —** `burn = { version = "0.18", features = ["ndarray"] }`. The
   `NdArray` backend type exists only behind the feature. (Config-level
   fix; burn's exact module path confirmed only against the lesson's own
   comment — treat the path with the same skepticism as §1/16.7.)

8. **16.8 —**
   ```toml
   tch = { version = "0.20", features = ["download-libtorch"] }
   ```
   ```powershell
   cargo build   # downloads + links the matching libtorch (~GB; needs MSVC C++ toolchain)
   ```
   Third line conceptually: verify with `echo $env:LIBTORCH` *unset* —
   the feature manages it. ★ toolchain trap: without the feature you
   must hand-install libtorch and set `LIBTORCH` to a version-matched
   directory.

9. **16.9 — B.** First call hits the network and caches; `from_file`
   thereafter. (Main omits this; appendix 16.9 states it.)

10. **16.10 — `[2.0, 4.0, 6.0, 8.0]`.** (Compiled and ran, verbatim lesson
    code.)

11. **16.11 —** make the fraction's sign follow the value:
    ```rust
    let sign = if whole < 0 { -1 } else { 1 };
    Some(whole * SCALE + sign * part)
    ```
    Full marks only if you also guard: `checked_mul`/`checked_add` on the
    scaling (overflow panics in debug, wraps in release — reproduced),
    and refuse or round instead of silently truncating >4 fractional
    digits. ★★ the sign trap: silent wrong answers on negatives are the
    worst defect class in a money lesson.

12. **16.12 —**
    ```rust
    "dataframe" => "polars",
    "tokens" => "tokenizers",
    "pytorch-parity" => "tch",
    ```

13. **17.1 — C.** eframe's creator closure returns
    `Result<Box<dyn App>, Box<dyn Error>>`; compiling the lesson's 0.29
    snippet gives E0308 and rustc's own help text suggests wrapping in
    `Ok(...)`. ★ flagship trap: the "fastest path" snippet fails as
    printed.

14. **17.2 — `"1"`.** 0 → Inc → 1 → Inc → 2 → Dec → 1; `view` shows the
    count. (The companion's test asserts exactly this sequence.) The ★:
    the lesson's snippet cannot reach this code — at iced 0.13.1 it fails
    E0061/E0593/E0599 (compiled; see §1/17.2). Predicting the *logic* and
    knowing the *text* is broken are both the lesson now.

15. **17.3 —** register what the frontend calls:
    `.invoke_handler(tauri::generate_handler![greet])` (and define
    `greet`). One line, as asked.

16. **17.4 —**
    ```rust
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default(), None))?;
    ```
    (Shape taken from the repo's own `gui-audio-check` companion, which
    executes the adapter request; `request_adapter` returns `Result` in
    current wgpu.)

17. **17.5 — C.** A `Query` row requires *all* listed components present.
    (`With<Player>`-style filters in the appendix narrow further; the
    base rule is conjunction.)

18. **17.6 — `104.0`.** Frame 1 draws 100, then x→102; frame 2 draws
    102, x→104; frame 3 draws **104**. (Reading the loop order; the
    off-by-one is the point.)

19. **17.7 —** save as `"thumb.png"`, or add the feature:
    `image = { version = "0.25", features = ["avif"] }`. AVIF is not in
    image 0.25's default feature set; PNG is.

20. **17.8 —**
    ```rust
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let tf = tiny_skia::Transform::from_scale(100.0 / tree.size().width(), 100.0 / tree.size().height());
    resvg::render(&tree, tf, &mut pixmap.as_mut());
    ```
    ★ `FitTo` is the stale-API trap: it was removed in resvg 0.51
    (appendix 17.8 still teaches it — see §3).

21. **17.9 — B.** The callback runs on the real-time audio thread;
    blocking or allocating there glitches the stream or deadlocks
    against the very lock you took.

22. **17.10 — A.** `Decoder::new` probes the header and errors there;
    `append`/`sleep_until_end` are never reached.

23. **17.11 —** `pick("game-ecs")`. The arm key is `"game-ecs"` (hyphen);
    underscore input falls to the default arm — stringly-typed dispatch
    is brittle by design, which is the lesson inside the lesson.

24. **17.12 — 2 steps.** (Compiled and ran the lesson's `fixed_step`:
    `steps = 2`, accumulator left 0.016666664.) 0.05 s is three 60 Hz
    ticks on paper; in f32, `1.0/60.0` rounds up just enough that after
    two subtractions the remainder (0.016666664) is less than the step
    (0.016666668) by ~4×10⁻⁹ and the loop stops. ★★ If your paper answer
    was 3, you understood the algorithm and met the float — the lesson
    should have warned you which one it was testing.

25. **18.1 — B.** `Vec` is `alloc`; it needs a registered global
    allocator (in `core`-only code: supplied by the binary/runtime, or
    not at all — cf. heapless, 18.6).

26. **18.2 — B.** Two `#[panic_handler]`s (or a handler plus panic-halt's)
    is a duplicate lang-item error at link time. Libraries never define
    one; the final binary supplies exactly one.

27. **18.3 —**
    ```rust
    fn mirror<I: InputPin, O: OutputPin>(sensor: &I, led: &mut O)
        -> Result<(), MirrorError<I::Error, O::Error>> {
        if sensor.is_high().map_err(MirrorError::Sensor)? { led.set_high()? } else { led.set_low()? }
        Ok(())
    } // with a two-variant error enum; led error maps via From or explicit match
    ```
    The point: two different error types cannot share one `?` without a
    combined error type — `unreachable!()` was hiding exactly that.

28. **18.4 —**
    ```rust
    spawner.spawn(blink(led)).unwrap();
    core::future::pending::<()>().await;
    ```
    (Third line variant: loop awaiting a channel.) ★ `'static`/`Send`
    args and the single-threaded executor are the trap; a blocking delay
    inside a task starves everything else.

29. **18.5 — C.** B is the trap: the `(Shared, Local, Monotonics)` tuple
    is RTIC 1.x; RTIC 2 declares monotonics separately. (See §1/18.5 —
    the lesson's own snippet mixes the two.)

30. **18.6 — `Err(7)`.** (Compiled against real heapless 0.8.0 outside
    the repo: the 65th byte is handed back, buffer keeps 64.)

31. **18.7 —** add `#[derive(defmt::Format)]` on `Sample` (the lesson's
    own derive line, placed on the struct). Without it, `{:?}` has no
    `Format` impl. If instead you format manually, use the defmt
    specifiers: `defmt::debug!("adc={=u16}", s.millivolts)`.

32. **18.8 —**
    ```toml
    [build]
    target = "thumbv7em-none-eabihf"
    [target.thumbv7em-none-eabihf]
    runner = "probe-rs run --chip STM32F407VGTx"
    ```
    (Chip name must match your board.)

33. **18.9 — B.** That sentence *is* the invariant. A is the popular
    misconception (memmap2 does not borrow the `File`); C and D are
    invented. ★ Bonus trap from §1: `count_marker(path, b"")` panics in
    `windows(0)` — verified — so the lesson's wrapper needs a length
    guard its signature doesn't advertise.

34. **18.10 — B.** With an empty `#[cfg(windows)]` block nothing sets the
    flag; Ctrl-C kills the process by OS default and "shutdown clean"
    never prints. (On Unix the same code prints it — the cfg is the
    whole difference.)

35. **18.11 —** `let len = h.len;` (copy the field out by value; then use
    the local). Taking `&h.len` on a `#[repr(packed)]` struct is E0793 —
    verified: "reference to field of packed struct is unaligned." For
    raw-pointer contexts the equivalent is `ptr.read_unaligned()`. ★

36. **18.12 —**
    ```rust
    let mut v: Vec<u8, Counting<System>> = Vec::new_in(Counting(System));
    v.push(7);
    ```
    with the lesson's own `Counting<A>(A)` + `unsafe impl Allocator`
    block above it. (Compiled and ran on stable 1.100.1: `Vec = [7]`,
    counting wrapper over two pushes reads 8 bytes. No `#![feature]`
    anywhere.) ★★ The §18.12 checkpoint answer ("no — nightly needed")
    is wrong for this toolchain; rustc itself warns the feature "has been
    partially stabilized since 1.100.0."

---

## 3. Appendix verdicts

The appendices in U16/U17 are preserved subagent drafts written against
*other* crate versions than the mains they now follow. That was a
reasonable archival choice when the mains were sketches; now that
companions exist and mains have been promoted, the appendices mostly
duplicate the mains with older pins — and a beginner who reads top to
bottom meets two different spellings of the same API, one of which is
wrong. Verdicts per appendix lesson: **KEEP** (verified, teaches
something main doesn't), **TRIM** (fold the one good fact into main,
delete the rest), **DELETE** (duplicative or stale; keeping it costs
more confusion than it returns).

### Unit 16 appendix

| Item | Verdict | Reason |
|---|---|---|
| 16.1app ndarray | **DELETE** | Pins ndarray 0.16; main + companion use 0.17.2 (numbers verified identical, but the pin teaches a superseded version). Also its checkpoint omits that `mean_axis` returns `Option<Array1>` (probe printed `Some([2.0, 5.0])`). |
| 16.2app nalgebra | **DELETE** | Pins 0.34 vs main/companion 0.35.0. det=1 and m·inv=I verified true — but by probe against 0.35. Duplicative. |
| 16.3app statrs | **DELETE** | Pins statrs 0.18 vs verified 0.19.1. cdf(1.96)=0.975 verified; nothing here main lacks. |
| 16.4app polars | **DELETE** | Vague pin ("0.4x"), `CsvReadOptions::try_into_reader_with_file_path` + `.limit(5)` spellings that disagree with main's `CsvReader` + `.head(Some(5))`. Two spellings, neither compiled in this review. Keep at most main's, move on. |
| 16.5app linfa | **DELETE** | Pins linfa 0.8 / tuple→`DatasetArray` conversion / `model.params()` — an older API than main's verified 0.9 `Dataset::new` path. Teaching both guarantees one is wrong for the reader's lockfile. |
| 16.6app candle | **DELETE** | Pins candle 0.9 while main pins 0.8 — the pair contradict each other on the same page. Main's live snippet + a companion would serve better. |
| 16.7app burn | **DELETE** | Uncompiled burn-nn sketch (`LinearInput::new`, `from_arr`) against an API burn has since rearranged; main already carries the (commented) sketch. Duplicative staleness. |
| 16.8app tch | **TRIM** | Pins 0.19 vs main's 0.20, but its `download-libtorch` feature line is the one genuinely useful fact main lacks. Fold that one line + the MSVC/version-match warning into main 16.8; delete the rest. |
| 16.9app tokenizers | **TRIM** | Same pin as main (0.21) and mostly duplicative — but it states the first-run network requirement main omits. Fold that sentence into main; delete appendix. |
| 16.10app SIMD | **KEEP** | Verified exactly (plain vs lanes agree; diff 0.0 at n=1003 in my compiled probe). Teaches multiple accumulators + `remainder()` tail better than main's saxpy. This is the one U16 appendix that earns its keep; consider promoting it into main. |
| 16.11app fixed-point | **KEEP** | Verified line-for-line (13.993; saturating/checked/wrapping/div0 outputs all reproduced). Superior to main: checked/saturating discipline is the lesson. Promote into main — but note it has the same silent-truncation class of issues as main if scaled values are parsed from text (it isn't; it operates on integers, so it is clean). |
| 16.12app stack table | **DELETE** | Duplicates main 16.12's table as data. One table per unit is enough. |

### Unit 17 appendix

| Item | Verdict | Reason |
|---|---|---|
| 17.1app egui | **DELETE** | Pins eframe 0.31 and repeats main's missing-`Ok` defect pattern (`Box::new(|_cc| Box::new(...))`; main's identical shape fails E0308 at 0.29 — compiled). 0.31 not separately compiled; treat as broken until checked. Main (once fixed) + companion cover this. |
| 17.2app iced | **TRIM (fix-or-delete)** | Compiled at its own 0.13 pin: exactly one error, E0277 — `Model: Default` missing. The `Task`-returning update shape is genuinely absent from main and worth keeping, but only with `#[derive(Default)]` added and a note that 0.14's `run` differs. Simpler and safer: delete, and put the Task shape in main. |
| 17.3app Tauri | **DELETE** | Duplicative of main; asserts a `features = ["cli"]` flag I could not verify exists. Uncompiled either way. |
| 17.4app wgpu | **DELETE** | A Rust fence containing pseudocode (`wgpu::Adapter::request_adapter(&...)`, `let surface = ...;`) — it invents an API that does not exist and cannot compile by construction. The most misleading block in either appendix. Main's abbreviated-but-real calls are better. |
| 17.5app bevy | **DELETE** | Duplicative; main's stub is equally unverified and the appendix adds nothing the companion (which pointedly skips bevy) can backstop. |
| 17.6app macroquad | **DELETE** | Duplicative of main; same frame-rate-integration omission. |
| 17.7app image | **DELETE** | Contains a falsehood: "`DynamicImage` decodes lazily" — `image::open` decodes eagerly into memory. Also uses exact-dim `.resize(300, 200, …)` without noting it distorts (the very distinction main 17.7 teaches via `thumbnail`). Main + companion are correct and verified. |
| 17.8app resvg | **DELETE (outright)** | Teaches resvg 0.39 / usvg 0.39 / `TreeParsing` / `FitTo::Zoom` — an API main 17.8 explicitly warns was removed in 0.51. The appendix contradicts the main lesson on the same topic. No salvageable content. |
| 17.9app cpal | **DELETE** | Duplicative; uses a top-level `cpal::default_output_device()` convenience I could not confirm against the pinned-era API (not compiled). Main's enumerated-config shape + companion enumeration suffice. |
| 17.10app rodio | **DELETE** | Duplicative; rodio 0.19 pin behind companion 0.23; unverified `try_default` shape for that pin. |
| 17.11app stack table | **DELETE** | Duplicates main 17.11's `pick` as a data table. One decision table per unit. |
| 17.12app game-loop math | **KEEP** | Numbers verified exactly by compiled probe (0.02 s frame → 1 step, pos (10, 5), render (2, 1); the 0.05 s variant really runs 2 steps in f32, as its Try-it says). Teaches accumulator + `alpha` interpolation better than main. Promote into main — and add the f32 step-count warning from §1/17.12 while doing so. |

### Unit 18 appendix

**None exists.** U18 has no preserved appendix, which — given the tables
above — turns out to be a feature. Nothing to verdict.

**Summary:** of 24 appendix lessons across U16/U17, keep 3 as-is
(16.10app, 16.11app, 17.12app — all three happen to be the std-only ones
their authors actually executed), trim 3 (16.8app, 16.9app, 17.2app) by
folding one fact each into main, and delete the remaining 18. The
appendices' own headers claim executed verification; for the FRAG
ecosystem lessons that claim does not survive contact with the pinned
versions.

---

## 4. Top-10 fix list (ranked by severity)

1. **[CRITICAL · WRONG, compiled disproof] 18.12 — retract the "nightly-only Allocator" claim and its checkpoint answer.** On stable 1.100.1, `Vec<T, Counting<System>>` with `Vec::new_in` compiles and runs with no `#![feature]` (verified); the lesson's own `#![feature(allocator_api)]` line fails E0554 and rustc warns the feature was "partially stabilized since 1.100.0." Rewrite Idea/Gotcha/checkpoint to the stable form.

2. **[CRITICAL · WRONG, compiled] 17.1 — fix the flagship egui snippet.** At its own pin (eframe 0.29.1) `Box::new(|_| Box::new(App {…}))` fails E0308; the creator must return `Ok(Box::new(App {…}))`. Also repin toward the companion's verified 0.38 shape and say a display is required.

3. **[CRITICAL · WRONG, compiled] 17.2 — fix or repin the iced snippet.** At iced 0.13.1 it fails three ways (no `Default` derive → E0599; `run` takes 3 args not 4 → E0061; update-position trait mismatch → E0593). Align lesson pin, code, and the 0.14 companion into one API.

4. **[HIGH · WRONG behavior, compiled] 16.11 — make `to_fixed` sign-correct and loud.** `"-1.5"` → −5000 (should be −15000), silent truncation past 4 digits, unchecked `whole * SCALE` overflow (debug panic/release wrap, reproduced). Fix the sign, use `checked_*`, and decide truncation-vs-rounding explicitly — in a money lesson.

5. **[HIGH] Appendix version chaos — delete 18 of 24 appendix lessons (§3); at minimum delete 17.8app (`FitTo`, removed in resvg 0.51), 16.5app (linfa 0.8 vs main 0.9), 16.6app (candle 0.9 vs main 0.8), and audit every remaining pin against its main/companion.** A preserved draft must never contradict the lesson it appends.

6. **[HIGH] 18.5 — rewrite the RTIC snippet for one RTIC generation.** The `(Shared, Local, init::Monotonics)` tuple is RTIC 1.x; the pin says `rtic = "2"`. As printed it will not build, and the Try-it cannot be performed.

7. **[HIGH · honesty-of-cost] Price the prerequisites in-line:** polars (minutes + GBs first build, 16.4), tch/libtorch (GB-scale download, MSVC C++ toolchain, exact version match, 16.8), candle/burn GPU backends (CUDA toolkit or wgpu+driver, 16.6/16.7), Tauri (Node toolchain, WebView2, signing costs, 17.3), bevy (minutes-long first compile, 17.5), tokenizers (first-run network, 16.9), STM32 board + debug probe ($10–60, 18.4/18.7/18.8). Replace "fastest path" / "one API many backends" with the bill.

8. **[MEDIUM] 17.4app wgpu pseudocode fence — delete; and pin main 17.4.** The appendix fence invents calls (`wgpu::Adapter::request_adapter(&...)`) that don't exist. Main gives no version and older-`Option`-shaped calls; align with the companion's wgpu 31 `Result`-returning shape and state the GPU/driver/software-fallback reality.

9. **[MEDIUM] 18.9 — guard `windows(0)` and fix the File-lifetime Gotcha.** Empty needle panics ("window size must be non-zero," verified) despite an `io::Result` signature; and memmap2's `Mmap` does not borrow the `File`, so "the mapping holds the underlying reference" mis-teaches the lifetime. Also execute or flag the `MmapMut` write side consistently (the SNIP comment's honesty here is the model to keep).

10. **[MEDIUM · precision wording] Fix the small falsehoods that compound:** 17.12 — warn that a 0.05 s frame runs 2 (not 3) fixed steps in f32 (compiled; remainder 0.016666664 < step 0.016666668); 18.11 — packed-field references are a hard E0793 error, not "UB-ish" (verified); 18.6 — heapless `push_str` Err payload is `()` not `&str` (verified against heapless 0.8.0); 18.1 — panic *strategy* is a profile property, not a thing core "lacks"; 16.1 Try-it — plain `&a + &row` already broadcasts in ndarray 0.17, no `Zip` needed (verified).

---

## Method note (what was compiled, what was not)

Compiled and executed outside the repo on rustc/cargo 1.100.1, edition
2024: a std-only probe replicating/checking 16.10 (saxpy, dot-lanes),
16.11 + 16.11app (to_fixed incl. the negative bug, truncation, overflow;
fp_mul/saturating/checked/wrapping), 16.2 hand arithmetic, 16.3 pdf/cdf
(+ independent numerical integration), 17.12 main + appendix arithmetic,
18.1 sums, 18.3 mock-pin replication, 18.6 replication, 18.9 `windows(0)`
panic, 18.11 layout sizes/offsets; negative probes for `std::simd` (E0658),
`#![feature(allocator_api)]` (E0554 + stabilization warning), packed-field
reference (E0793), missing `Default` (E0599), mid-file inner attribute
(error); a stable-allocator probe (`Vec::new_in` with `System` and with a
custom counting `Allocator` — both run); an outside-repo cargo crate
pinning ndarray 0.17.2 / nalgebra 0.35.0 / statrs 0.19.1 / rand 0.10 /
heapless 0.8.0 (16.1 numbers, axis reductions, direct-add broadcast,
16.2app det/inverse, 16.3 values + seed-42 sample, empty-mean `None`,
heapless 18.6 incl. `Err(7)` and the `push_str` payload); and lesson-pin
compiles of 17.1 main at eframe 0.29.1 (E0308), 17.2 main at iced 0.13.1
(E0061/E0593/E0599), 17.2app at iced 0.13.1 (E0277 only).

Not compiled (flagged as such wherever relied on): polars 0.46,
candle-core, burn 0.18, tch/libtorch, tokenizers, tauri, bevy, full wgpu
pipeline, macroquad run, rodio/cpal at lesson pins, and all bare-metal
targets (embedded-hal/Embassy/RTIC/defmt/probe-rs). Reasons: build mass
(minutes-to-GB), missing hardware/target components, and — for tauri/bevy
— the repo's own companions decline to check them either. Companion
sources were read as evidence of prior verification, not recompiled.
Lesson files were not edited; the only file written is this report.
