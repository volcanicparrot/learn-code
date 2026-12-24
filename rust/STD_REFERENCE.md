# Standard Library Reference — What ships with Rust

`std` is huge; nobody memorises it. Mastery = knowing *where things live*
and reaching for docs.rs reflexively. This file maps every major `std`
module and the types you'll actually use, with the doc URL pattern:
`https://doc.rust-lang.org/std/<module path>/`.

Baseline: Stable **1.100.1**, edition 2024, `std` (+ `core`/`alloc`).

---

## Module map (std::*)

| Module | Contains | Reach for it when |
|---|---|---|
| `std::collections` | `Vec`, `HashMap`, `HashSet`, `VecDeque`, `BinaryHeap`, `BTreeMap`, `BTreeSet`, `LinkedList`, `HashMap` entry API | any collection beyond arrays |
| `std::string` | `String`, `ToString`, `ToOwned` | owned text |
| `std::str` | `str`, `from_utf8`, `from_utf8_unchecked` (unsafe) | borrowed text slices |
| `std::borrow` | `Cow`, `ToOwned`, `Borrow` | clone-on-write / generic owned-or-borrowed |
| `std::vec` | `Vec`, `IntoIter` | growable arrays |
| `std::boxed` | `Box` | heap indirection, trait objects |
| `std::rc` / `std::sync` | `Rc`/`Weak`, `Arc`/`Weak`, `Mutex`, `RwLock`, `Condvar`, `Once`, `OnceLock`, `LazyLock`, `mpsc`, barriers | shared ownership & locking |
| `std::cell` | `Cell`, `RefCell`, `OnceCell`, `UnsafeCell` | interior mutability |
| `std::option` / `std::result` | `Option`, `Result` | absence / fallible ops |
| `std::iter` | `Iterator`, adapters, `FromIterator`, `Extend`, `repeat`, `once`, `empty`, `successors`, `from_fn` | lazy sequences |
| `std::slice` | `[T]` methods: `sort`, `binary_search`, `windows`, `chunks`, `split_at`, `fill`, `rotate_left`, `copy_within` | slice algorithms |
| `std::fmt` | `Display`, `Debug`, `format!`, `write!`, `Formatter` | `{}`, `{:?}`, custom printing |
| `std::io` | `Read`/`Write`, `stdin/stdout/stderr`, `BufReader/BufWriter`, `Cursor`, `Error`, `ErrorKind` (`NotFound`, `PermissionDenied`, … — compare via `e.kind()`), `Seek`, `StdinLock` | all IO |
| `std::fs` | `File`, `read_to_string`, `write`, `metadata`, `remove_file`, `rename`, `create_dir_all`, `copy`, `canonicalize` | filesystem |
| `std::path` | `Path`, `PathBuf`, components, `extension`, `join` | platform paths |
| `std::env` | `args()`, `var()`, `current_dir()`, `set_var` (unsafe 2024), `temp_dir()` | env/args/cwd |
| `std::process` | `Command`, `Child`, `Stdio`, `ExitCode`, `output()` | child processes |
| `std::time` | `Duration`, `Instant`, `SystemTime`, `sleep` (blocking!) | clocks & waits |
| `std::thread` | `spawn`, `scope`, `park/unpark`, `sleep`, `yield_now`, `available_parallelism`, `current` | threads |
| `std::future` | `Future`, `poll_fn`, `ready` | async plumbing |
| `std::task` | `Context`, `Poll`, `Waker`, `noop_waker` | writing executors (advanced) |
| `std::pin` | `Pin`, `pin!` | pinning self-referential futures |
| `std::ptr` | raw pointers, `NonNull`, `null_mut`, `slice_from_raw_parts` (unsafe) | unsafe/FFI |
| `std::mem` | `size_of`, `align_of`, `transmute` (unsafe), `forget`, `ManuallyDrop`, `MaybeUninit`, `take`, `replace`, `swap`, `drop(x)` (end a value's life now) | memory tricks (mostly unsafe) |
| `std::ops` | `Add`…, `Deref`, `Drop`, `Fn`…, `Range`, `Index`, `ControlFlow` | operator/control traits |
| `std::convert` | `From`, `Into`, `TryFrom`, `TryInto`, `AsRef`, `AsMut` | conversions |
| `std::clone`/`copy`/`default` | `Clone`, `Copy`, `Default` | derives |
| `std::marker` | `PhantomData`, `Send`, `Sync`, `Sized`, `Unpin`, `Copy` | type-level markers |
| `std::any` | `Any`, `type_name` | runtime type info / downcasting |
| `std::error` | `Error` trait | error types |
| `std::panic` | `panic_any`, `catch_unwind`, `set_hook`, `resume_unwind` | panic catching |
| `std::backtrace` | `Backtrace` | captured backtraces |
| `std::num` | `NonZero*`, `Saturating`, `Wrapping`, `Reverse` | numeric wrappers |
| `std::cmp` | `Ord`, `PartialOrd`, `Eq`, `PartialEq`, `Ordering::{Less,Equal,Greater}` (+ `.cmp()`), `min`, `max`, `clamp` | ordering/comparison |
| `std::hash` | `Hasher`, `Hash`, `BuildHasher`, `RandomState` | custom hashing |
| `std::char` | `char` methods, `from_digit`, `is_alphabetic`… | char classification |
| `std::ascii` | `AsciiChar`, `escape_default` | ASCII helpers |
| `std::ffi` | `CString`, `CStr`, `OsString`, `OsStr`, `c_char`, `c_int`… | FFI boundaries |
| `std::os` | `unix`, `windows`, `fd`, `raw` | platform-specific APIs |
| `std::arch` | SIMD intrinsics (`x86_64`, `aarch64`) | unsafe SIMD |
| `std::simd` | portable SIMD (`#[simd]`, unstable-ish rollout) | vector ops (check stability) |
| `core::` / `alloc::` | no_std cores of the above | embedded/no_std crates |

## Core types cheat-table

| Type | Kind | Use |
|---|---|---|
| `String` / `&str` | owned / borrowed UTF-8 | text (see SYNTAX §8) |
| `Vec<T>` / `&[T]` | owned growable / borrowed slice | sequences |
| `Box<T>` / `Box<[T]>` / `Box<dyn Trait>` | heap pointer | recursion, trait objects |
| `Rc<T>` / `Arc<T>` (+`Weak`) | shared ownership | DAGs, memoised graphs |
| `Option<T>` / `Result<T,E>` | enums | absence / errors |
| `Cell<T>` / `RefCell<T>` | interior mutability | `Copy` fields / runtime-checked |
| `Mutex<T>` / `RwLock<T>` | locks | thread-safe shared state |
| `OnceLock<T>` / `LazyLock<T>` | init-once globals | config, caches |
| `HashMap<K,V>` / `BTreeMap<K,V>` | hash / sorted maps | lookup |
| `HashSet<T>` / `BTreeSet<T>` | hash / sorted sets | uniqueness |
| `VecDeque<T>` | double-ended queue ring buffer | queues |
| `BinaryHeap<T>` | max-heap | priority queues |
| `LinkedList<T>` | doubly-linked | rare (O(1) splice) |
| `Cow<'a, B>` | borrowed-or-owned | parse-then-maybe-allocate |
| `Pin<P>` | pinned pointer | futures |
| `PathBuf` / `Path` | owned / borrowed paths | filesystem |
| `Duration` / `Instant` | spans / monotonic clocks | timing (prefer external crates for calendars) |

## Format-spec mini-language (inside `{}`)

`{:?}` Debug · `{:#?}` pretty · `{}` Display · `{:x}/{:X}` hex ·
`{:b}` binary · `{:o}` octal · `{:e}` scientific · `{:>10}` right-align
width 10 · `{:<10}` left · `{:^10}` centre · `{:.2}` precision 2 ·
`{:+}` force sign · `{:08}` zero-pad · `{:,}` (unstable grouping —
avoid) · `{name}` captured identifier · `{0}` positional.

## Doc searching that actually works

- `cargo doc --open` → your crate's docs with source links.
- docs.rs: `docs.rs/<crate>/<version>/<crate>/` — every published crate.
- `rustdoc` intra-links: [`float::INFINITY`](https://doc.rust-lang.org/std/primitive.f64.html#associatedconstant.INFINITY).
- In-editor: `rust-analyzer` hover → "Go to definition" lands in std source.
- `rustc --explain E0xxx` prints the long error explanation locally.

## Edition-2024 std deltas (don't trip on old tutorials)

- Prelude gains `Future` + `IntoFuture`.
- `Box<[T]>` implements `IntoIterator`.
- `std::env::set_var`/`remove_var` are `unsafe fn`.
- `Infallible` is now an alias of the never type `!`.
- `String::into_chars` / `Vec::try_remove` etc. added in 1.101-ish
  (check `cargo doc` for your pinned toolchain).
- `box` patterns are no longer syntactic sugar (removed 1.100).
