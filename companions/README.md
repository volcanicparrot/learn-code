# Runnable Companions

These three crates contain the executed examples behind the ecosystem and data lessons. They use the repo-pinned versions recorded in each `Cargo.toml`/`Cargo.lock`.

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

Covers Unit 16 lessons 16.1–16.3:

- ndarray shape/sum/mean/index
- nalgebra dot/cross/norm/matrix-vector product
- statrs normal CDF/PDF/sampling with rand 0.10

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
