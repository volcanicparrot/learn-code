# Runnable Companions

These five crates contain the executed examples behind the ecosystem, data, async, web, auth, systems and media lessons. They use the repo-pinned versions recorded in each `Cargo.toml`/`Cargo.lock`.

## ecosystem

Covers Unit 7 lessons 7.1–7.6:

- serde/serde_json round-trip
- thiserror typed errors + anyhow context
- clap derive CLI (`--help` and positional argument verified)
- tracing instrumented function
- cached regex email capture
- rayon parallel square sum

Run (this repo carries a local mingw-w64 gcc 16.2 under
`.toolchain/mingw64/` — gitignored, ~700 MB unpacked; prepend its `bin`
so both `gcc` and `dlltool.exe` are found. Reinstall details:
WinLibs `winlibs-x86_64-posix-seh-gcc-16.2.0-mingw-w64ucrt-14.0.0-r3.zip`
from github.com/brechtsanders/winlibs_mingw, extracted to `.toolchain/`):

```powershell
$env:PATH = "$PWD\.toolchain\mingw64\bin;" + $env:PATH
cargo test --manifest-path companions/ecosystem/Cargo.toml
cargo run --manifest-path companions/ecosystem/Cargo.toml -- input.txt
```

## data

Covers Unit 16 lessons 16.1–16.3 and 16.5:

- ndarray shape/sum/mean/index
- nalgebra dot/cross/norm/matrix-vector product
- statrs normal CDF/PDF/sampling with rand 0.10
- rand 0.10 `RngExt::random_range` / `random()` (seeded, Unit 1.24 / SYNTAX / ROADMAP)
- linfa 0.9 linear regression (needs a renamed ndarray 0.16 copy — linfa pins it)

```powershell
$env:PATH = "$PWD\.toolchain\mingw64\bin;" + $env:PATH
cargo test --manifest-path companions/data/Cargo.toml
```

## tools

Covers Unit 7 lessons 7.7–7.9 and 7.12:

- insta snapshot tests (snapshot files committed under `tests/snapshots/`)
- proptest properties and Criterion bench behind `--features heavy`
  (their `alloca` needs a C compiler). Executed 2026-12-25 with the
  repo-local gcc: proptest's first run shrank an overflow panic in `add`
  (unbounded `u64` strategies) — now bounded deliberately; Criterion
  bench ran in `--test` mode. Also set `$env:CC = 'gcc'`.

```powershell
$env:PATH = "$PWD\.toolchain\mingw64\bin;" + $env:PATH
cargo test --manifest-path companions/tools/Cargo.toml --test snapshot
cargo test --manifest-path companions/tools/Cargo.toml --features heavy --test property
cargo bench --manifest-path companions/tools/Cargo.toml --features heavy --bench clone_vs_borrow -- --test
```

The snapshot test runs without `heavy`; heavy needs the local gcc on PATH.

## async-web

Covers Units 5, 6, 8, 12, 14 and 18 (Wave B):

- tokio `join!` / `select!` / `timeout` / `spawn` / bounded `mpsc` channel
- `futures` stream iteration (`StreamExt::next`) — no stable std `Stream`
- axum 0.8 Router with `/health` + `/users/{id}` tested via `tower` oneshot (no socket)
- TCP echo server (`run_echo_server`) tested on an ephemeral port
- argon2 0.5 password hash/verify (0.6 changed the API — pin `0.5`)
- memmap2 read-only `ERR` triple counting
- reqwest 0.12 (rustls) client executed against a local axum server
- sqlx 0.9 sqlite (bundled) binds-only round-trip on in-memory DB

```powershell
$env:PATH = "$PWD\.toolchain\mingw64\bin;" + $env:PATH
cargo test --manifest-path companions/async-web/Cargo.toml
cargo run --manifest-path companions/async-web/Cargo.toml
```

reqwest/sqlx need the local gcc on PATH (`ring` and bundled sqlite are
C builds; set `$env:CC = 'gcc'`). trunk/browser serving is not installed —
see `wasm` below for what was executed (wasm32 build + Node run).

## media

Covers Unit 17.7–17.8 (Wave C):

- `image` 0.25 PNG encode/decode, `thumbnail`, pixel access
- `resvg` 0.51 + `usvg` 0.51 + `tiny-skia` 0.12 SVG -> Pixmap -> PNG
  (0.51 dropped `FitTo`; scaling is a `Transform` now)

```powershell
$env:PATH = "$PWD\.toolchain\mingw64\bin;" + $env:PATH
cargo test --manifest-path companions/media/Cargo.toml
cargo run --manifest-path companions/media/Cargo.toml
```

GUI/audio frameworks live in `gui-audio-check` below (compile-checked;
audio/wgpu partially executed). tauri/bevy are not compile-checked —
see that section.

## wasm

Covers Unit 14.10 (`wasm-bindgen`):

- `#[wasm_bindgen] greet/add` compiled for `wasm32-unknown-unknown`
- glue generated with `wasm-bindgen-cli 0.2.131 --target nodejs`,
  both exports executed under Node (`hello, killywilly`, `5`)

```powershell
$env:PATH = "$PWD\.toolchain\mingw64\bin;" + $env:PATH
cargo build --manifest-path companions/wasm/Cargo.toml --target wasm32-unknown-unknown
.toolchain\wasm-bindgen-cli\bin\wasm-bindgen.exe --target nodejs --out-dir companions/wasm/pkg companions/wasm/target/wasm32-unknown-unknown/debug/wasm.wasm
node -e "const m=require('./companions/wasm/pkg/wasm.js'); console.log(m.greet('killywilly'), m.add(2,3))"
cargo test --manifest-path companions/wasm/Cargo.toml
```

Host notes: `rustup target add wasm32-unknown-unknown` fails here with a
cross-drive rename error (`.rustup\tmp` vs toolchain on another drive);
the std component was installed manually from
`static.rust-lang.org/dist/rust-std-1.100.1-wasm32-unknown-unknown.tar.xz`
into the toolchain's `lib\rustlib\`. `wasm-bindgen-cli` was
`cargo install`ed (locked, 0.2.131) into `.toolchain/wasm-bindgen-cli/`.
Generated `companions/wasm/pkg/` is gitignored.
