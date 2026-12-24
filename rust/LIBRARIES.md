# Rust Ecosystem — Curated Library Atlas (~230 crates)

The Rust ecosystem is vast: crates.io hosts 170k+ crates and lib.rs tracks
the active subset. Nobody learns "all" of them — mastery means knowing
*which five crates solve your problem class*, how to vet them, and how to
read their docs. This atlas lists the canonical, battle-tested crates by
domain, with the one-line job each does. Start with the ⭐ "reach first"
crate per domain; learn alternatives only when the first fails you.

**Vetting checklist before adopting any crate**
1. Last release < 12 months ago? Maintenance status on its repo?
2. Downloads/week (crates.io) and reverse dependencies sane?
3. Licence permissive (MIT/Apache-2.0) and documented?
4. `cargo audit` clean? Does it pull `unsafe` deps you don't want?
5. Read its `README` + the module you need — never adopt blind.

**Catalogue indexes (the "few hundred" and beyond):**
[lib.rs](https://lib.rs) (best curated index) ·
[crates.io/categories](https://crates.io/categories) (official taxonomy) ·
[docs.rs](https://docs.rs) (rendered API docs) ·
[blessed.rs](https://blessed.rs) (opinionated "blessed" picks) ·
[awesome-rust](https://github.com/rust-unofficial/awesome-rust) (community list).
Search syntax: `cargo search <term>`; browse: `lib.rs/<category>`.

Legend: ⭐ reach-first · (async) async-native · (no-std) works without std.

---

## 1. Serialization & data formats ⭐
| Crate | One-liner |
|---|---|
| ⭐ `serde` (+`serde_json`, `toml`, `serde_yaml`) | THE (de)serialization framework; derive `Serialize`/`Deserialize` |
| `bincode` | Compact binary encoding (fast, not self-describing) |
| `postcard` | No-std serde for embedded/wire formats |
| `prost` / `tonic` | Protocol Buffers codegen + gRPC (async) |
| `csv`, `tsv` | CSV/TSV reading-writing |
| `html5ever` / `scraper` | HTML parsing + CSS selectors |
| `quick-xml` | Streaming XML |
| `ron` | Rusty Object Notation (human-readable, Rust-like) |
| `config` | Layered config files (toml/yaml/json/env) |
| `either`, `itertools` | Infra types: `Either<A,B>`, iterator extensions |

## 2. Error handling & logging ⭐
| ⭐ `anyhow` | Binary-app errors: context chains, `?` everywhere |
| ⭐ `thiserror` | Derive `Error` enums for libraries |
| `eyre` | anyhow-style reports with backtraces/sections |
| ⭐ `tracing` (+`tracing-subscriber`) | Structured logging + spans (async-aware) |
| `log` + `env_logger` / `simplelog` | Classic facade + simple env-driven logger |
| `slog` | Structured logging framework (older, still used) |
| `flexi_logger` | File-rotating logger |
| `miette` | Fancy graphical diagnostics (clap-style errors) |

## 3. CLI apps ⭐
| ⭐ `clap` (derive) | Argument parsing — the standard |
| `argh`, `pico-args`, `bpaf` | Lighter/functional clap alternatives |
| `dialoguer`, `inquire` | Interactive prompts (select/input/confirm) |
| `indicatif` | Progress bars/spinners |
| `console`, `owo-colors`, `colored` | Terminal styling |
| `ratatui` | Terminal UIs (new name for tui-rs) |
| `crossterm` | Cross-platform terminal control/events |
| `inquire` / `skim` | Prompts / fuzzy finder widget |

## 4. Async runtime & concurrency ⭐
| ⭐ `tokio` (async) | The async runtime: tasks, timers, IO, sync primitives |
| `async-std` (async) | Batteries-included runtime (thread-per-task model) |
| `smol` (async) | Tiny fast executor stack |
| `futures` (async) | `Stream`/`Future` combinators, `select!` helpers |
| `async-trait` | `#[async_trait]` for dyn async-trait objects |
| `rayon` | Data-parallel iterators (`par_iter`) — CPU-bound workhorse |
| `crossbeam` (+`crossbeam-channel`) | Low-level concurrency: scoped threads, channels, atomics |
| `parking_lot` | Faster `Mutex`/`RwLock` replacements |
| `dashmap` | Concurrent sharded `HashMap` |
| `once_cell` | `OnceCell`/`Lazy` (prefer std `OnceLock`/`LazyLock` 2024) |

## 5. Web servers & frameworks ⭐
| ⭐ `axum` (async) | Tower-based HTTP framework (tokio team) |
| `actix-web` (async) | Fast actor-model web framework |
| `rocket` (async) | Macro-driven, ergonomic APIs |
| `warp` (async) | Composable filters (older axum predecessor) |
| `tower` (async) | Middleware/service ecosystem (axum builds on it) |
| `poem`, `salvo` (async) | Modern axum-alternatives |
| `askama`, `tera`, `handlebars` | HTML templating engines |
| `utoipa` | OpenAPI docs from axum types |

## 6. HTTP clients & networking ⭐
| ⭐ `reqwest` (async) | Blocking + async HTTP client (hyper under the hood) |
| `ureq` | Tiny blocking HTTP client (no async) |
| `hyper` (async) | Low-level HTTP/1+2 engine |
| `isahc` | libcurl-backed client |
| `tonic` (async) | gRPC client/server over HTTP/2 |
| `tokio-tungstenite` (async) | WebSocket client/server |
| `socket2` | Socket options/types std lacks |
| `mio` (async) | Poll-based event loop (under tokio) |
| `trust-dns` / `hickory-dns` (async) | DNS client |
| `quinn` (async) | QUIC transport (HTTP/3) |
| `mqtt`/`rumqttc` (async) | MQTT IoT messaging |
| `redis`, `lapin` (async) | Redis / RabbitMQ-AMQP clients |

## 7. Databases & storage ⭐
| ⭐ `sqlx` (async) | Compile-time-checked SQL (Postgres/MySQL/SQLite) |
| `diesel` (+`diesel-async`) | ORM + query builder (sync, mature) |
| `sea-orm` (async) | Async ORM over sqlx |
| `rusqlite` | SQLite bindings |
| `sled` | Embedded KV store (pure Rust) |
| `rocksdb` / `rust-rocksdb` | RocksDB bindings |
| `mongodb` (async) | Official MongoDB driver |
| `redis` (async) | Redis client (see above) |
| `surrealdb` | Multi-model embedded/cloud DB |
| `redb` | Embedded KV store (modern sled successor) |
| `sqlx` migrations / `refinery` | Schema migrations |

## 8. Parsing, regex & text ⭐
| ⭐ `regex` | Regex engine (linear time, unicode) |
| `regex-automata`, `aho-corasick`, `memchr` | Regex internals (grep-grade speed) |
| `nom` | Parser combinators |
| `pest` | PEG grammar parsing |
| `winnow` | Modern nom successor (fast, error-rich) |
| `chumsky` | Parser combinators with great errors |
| `syn`, `quote`, `proc-macro2` | Proc-macro toolkit (write derive macros) |
| `unicode-segmentation`, `unicode-normalization` | Grapheme clusters, NFC/NFD |
| `difflib`, `similar` | Diff algorithms |

## 9. Date/time, numbers, math ⭐
| ⭐ `chrono` | Dates/times (the classic) |
| `time` | Dates/times (serde-friendly, no-std) |
| `jiff` | Modern date/time (BurntSushi; zoneinfo-correct) |
| `humantime` | Human durations ("2h 15m") |
| `rand` | Random numbers (the standard RNG). 0.10: `use rand::RngExt; rand::rng().random_range(1..=100)` |
| `fastrand` | Tiny fast RNG |
| `num-traits`, `num-bigint`, `num-rational` | Numeric traits, big integers/rationals |
| `ndarray` | N-d arrays (numpy-like) |
| `statrs` | Statistics distributions/tests |
| `nalgebra` | Linear algebra (games/graphics) |
| `cgmath`, `glam` | Math vectors/matrices (graphics) |

## 10. Filesystem, OS & processes ⭐
| ⭐ `std::fs`/`Path` (built-in) | Most file ops need no crate |
| `walkdir` | Recursive directory walking |
| `ignore` | .gitignore-aware walking (ripgrep's engine) |
| `glob`, `globset` | Glob patterns |
| `tempfile` | Temp files/dirs with auto-cleanup |
| `notify` | Filesystem watcher (inotify/FSEvents) |
| `fs2`, `fs-err` | File locks / better fs errors |
| `which` | Find binaries on PATH |
| `open` | Open paths with the OS default app |
| `dirs`, `directories` | OS config/home/cache dirs |
| `libc`, `nix`, `windows-sys` | Raw OS APIs (unsafe) |
| `signal-hook` | Unix signal handling |
| `shared_child`, `duct` | Subprocess mgmt (duct = ergonomic) |

## 11. Compression, crypto & encoding ⭐
| ⭐ `flate2`, `zstd`, `bzip2`, `xz2` | gzip/zstd/bzip2/xz |
| `tar`, `zip` | Archives |
| `sha2`, `sha3`, `blake3` | Hashing (blake3 = fastest modern) |
| `argon2`, `bcrypt`, `scrypt` | Password hashing |
| `ring`, `rustls` (async) | TLS stacks (rustls = pure Rust, preferred) |
| `openssl` | OpenSSL bindings |
| `base64`, `hex` | Text encodings |
| `uuid` | UUID generation/parsing |
| `semver` | Semantic versioning |
| `ed25519-dalek`, `rand` signers | Signing keys |

## 12. Testing, docs & dev tooling ⭐
| ⭐ built-in `#[test]` (+doc-tests) | Unit/integration/doc tests |
| `cargo-nextest` | Faster parallel test runner (install, don't depend) |
| `criterion` | Benchmarking framework |
| `insta` | Snapshot testing |
| `proptest`, `quickcheck` | Property-based testing |
| `mockall` | Mock objects for traits |
| `testcontainers` | Real DB/container fixtures in tests |
| `cargo-audit`, `cargo-deny`, `cargo-outdated` | Security/license/upgrades (install) |
| `cargo-watch`, `bacon` | Re-run on change (install) |
| `cargo-expand` | Macro expansion viewer (install) |
| `miette`, `ariadne`, `annotate-snippets` | Pretty compiler-style diagnostics |

## 13. GUI, graphics & games ⭐
| ⭐ `egui` / `eframe` | Immediate-mode GUI (fastest to productivity) |
| `iced` | Elm-architecture GUI toolkit |
| `gtk4`, `slint` | Native desktop widgets |
| `tauri` | Web-frontend desktop apps (Rust backend) |
| `wgpu` | WebGPU abstraction (graphics compute/render) |
| `bevy` | Game engine (ECS, data-oriented) |
| `macroquad` | Friendly 2D game framework |
| `ggez` | 2D game framework |
| `image`, `imageproc` | Image decode/encode/filter |
| `resvg`, `tiny-skia` | SVG rendering / 2D drawing |

## 14. Audio, video & media ⭐
| `cpal` | Cross-platform audio IO |
| `rodio` | Audio playback (cpal-based) |
| `symphonia` | Pure-Rust audio decoding |
| `ffmpeg-next` | FFmpeg bindings |
| `opus`, `rubato` | Codec / resampling |

## 15. ML & data science ⭐
| `candle` | ML framework (HuggingFace; tensors/autograd) |
| `burn` | Deep-learning framework (backend-flexible) |
| `tch` | Libtorch bindings |
| `ndarray` | Arrays (see §9) |
| `polars` (Rust core) | DataFrames (fastest; mind the build) |
| `linfa` | Classical ML (regression, clustering) |
| `smartcore` | ML algorithms library |
| `tokenizers` | HF tokenizers (Rust core) |

## 16. Embedded & no_std ⭐
| `embedded-hal` (no-std) | Hardware abstraction traits |
| `embassy` (async) | Async embedded runtime (the modern standard) |
| `rtic` | Real-time interrupt-driven concurrency |
| `cortex-m`, `riscv` (no-std) | CPU-specific registers/support |
| `defmt` | Deferred-formatting logging (tiny) |
| `heapless` (no-std) | Fixed-capacity collections |
| `embedded-io`, `embedded-storage` (no-std) | IO/storage traits |
| `probe-rs` | Debug/flash tooling (install) |

## 17. Wasm & FFI ⭐
| `wasm-bindgen`, `web-sys`, `js-sys` | JS interop for wasm |
| `wasm-pack`, `trunk` | Build/deploy tooling (install) |
| `bindgen` | C header → Rust bindings (build-time) |
| `cc` | Compile C in build.rs |
| `cbindgen` | Rust → C header |
| `pyo3` | Python extension modules |
| `neon` | Native Node.js addons |

## 18. Misc power tools ⭐
| `itertools` | 100+ iterator adapters std lacks |
| `either`, `thiserror`, `anyhow` | (see §1/§2) |
| `bitflags`, `enumset` | Bitflag types |
| `once_cell`→ std `OnceLock` | (std now; see §4) |
| `smallvec`, `arrayvec`, `tinyvec` | Stack-allocated small collections |
| `indexmap`, `hashbrown` | Order-preserving/faster maps |
| `ordered-float`, `float-cmp` | Float hashing/comparison |
| `type-map`, `inventory` | Plugin registries / type-erased maps |
| `glob-match`, `wildmatch` | Wildcard matching |
| `snafu` | Error types with contexts (thiserror alt) |

## "Cool stuff" — projects worth studying

- [`ripgrep`](https://github.com/BurntSushi/ripgrep) — the grep rewrite that
  made Rust famous; read its `ignore`/`regex-automata` crates.
- [`bat`](https://github.com/sharkdp/bat) — `cat` with syntax highlighting.
- [`fd`](https://github.com/sharkdp/fd) — find, the friendly way.
- [`exa`/`eza`](https://github.com/eza-community/eza) — `ls` replacement.
- [`delta`](https://github.com/dandavison/delta) — beautiful git diffs.
- [`zellij`](https://github.com/zellij-org/zellij) — terminal multiplexer.
- [`helix`](https://github.com/helix-editor/helix) — Kakoune-inspired editor.
- [`alacritty`](https://github.com/alacritty/alacritty) — GPU terminal.
- [`reshade`/`sled`](https://github.com/spacejam/sled) — embedded KV study.
- [`tokio`](https://github.com/tokio-rs/tokio) + [`axum`](https://github.com/tokio-rs/axum) — read the async;
  [`hyper`](https://github.com/hyperium/hyper) for HTTP internals.
- [`bevy`](https://github.com/bevyengine/bevy) — ECS game engine architecture.
- [`redox`](https://github.com/redox-os/redox) — Rust OS (systems reading).
- [`rust-analyzer`](https://github.com/rust-lang/rust-analyzer) — the language server.
- [`cargo`](https://github.com/rust-lang/cargo) itself — CLI design study.
