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

Run (Windows GNU host: prepend MinGW binutils so `dlltool.exe` is found):

```powershell
$env:PATH = 'C:\msys64\mingw64\bin;' + $env:PATH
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
$env:PATH = 'C:\msys64\mingw64\bin;' + $env:PATH
cargo test --manifest-path companions/data/Cargo.toml
```

## tools

Covers Unit 7 lessons 7.7–7.9 and 7.12:

- insta snapshot tests (snapshot files committed under `tests/snapshots/`)
- proptest properties and Criterion bench are behind `--features heavy`
  because `alloca` requires a C compiler (`gcc`/`clang`), which this host
  does not provide. On a host with a C compiler:

```powershell
$env:PATH = 'C:\msys64\mingw64\bin;' + $env:PATH
cargo test --manifest-path companions/tools/Cargo.toml --test snapshot
cargo test --manifest-path companions/tools/Cargo.toml --features heavy --test property
cargo bench --manifest-path companions/tools/Cargo.toml --features heavy --bench clone_vs_borrow -- --test
```

The snapshot test runs without `heavy`; the heavy commands are documented but were not executed on this host for the reason above.

## async-web

Covers Units 5, 6, 8, 12, 14 and 18 (Wave B):

- tokio `join!` / `select!` / `timeout` / `spawn` / bounded `mpsc` channel
- `futures` stream iteration (`StreamExt::next`) — no stable std `Stream`
- axum 0.8 Router with `/health` + `/users/{id}` tested via `tower` oneshot (no socket)
- TCP echo server (`run_echo_server`) tested on an ephemeral port
- argon2 0.5 password hash/verify (0.6 changed the API — pin `0.5`)
- memmap2 read-only `ERR` triple counting

```powershell
$env:PATH = 'C:\msys64\mingw64\bin;' + $env:PATH
cargo test --manifest-path companions/async-web/Cargo.toml
cargo run --manifest-path companions/async-web/Cargo.toml
```

Not executed here: reqwest/rustls (needs a C compiler for `ring`), sqlx
(needs a database), wasm-bindgen/trunk (needs its toolchain).

## media

Covers Unit 17.7–17.8 (Wave C):

- `image` 0.25 PNG encode/decode, `thumbnail`, pixel access
- `resvg` 0.51 + `usvg` 0.51 + `tiny-skia` 0.12 SVG -> Pixmap -> PNG
  (0.51 dropped `FitTo`; scaling is a `Transform` now)

```powershell
$env:PATH = 'C:\msys64\mingw64\bin;' + $env:PATH
cargo test --manifest-path companions/media/Cargo.toml
cargo run --manifest-path companions/media/Cargo.toml
```

Not executed here: eframe/iced/tauri/wgpu/bevy/macroquad GUIs (need a
display/GPU stack), cpal/rodio audio (need an audio device).
