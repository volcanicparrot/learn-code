# Unit 14 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 14.1)

· 14.1 MCQ [B] † — B.**
Clap `parse()` handles errors/help by exiting the process (usage
errors exit 2, usage text to stderr); `try_parse()` returns the
`Result` (`ErrorKind::ValueValidation`, exit_code 2 — probed: `done abc`
→ kind=ValueValidation, process exit 2; `list --done-only` →
parsed `List { done_only: true }`, exit 0) so tests can assert
without killing the harness.
`done abc` never reaches your `match` — exhaustiveness protects
subcommand handling, not argument validation, which clap owns.

## Q2 (lesson 14.2)

· 14.2 Predict [A] ★ † — `$?=False`, `$LASTEXITCODE=1`, stderr.**
Probed with the lesson's exact main returning `ExitCode::from(1)`:
stderr gets `error: demo failure`; immediate `$?` is `False`
(PowerShell boolean, PS7 semantics), `$LASTEXITCODE` is `1`.
Examiners: any answer quoting `$? = 1` has imported bash semantics
into pwsh — the exact trap. Data/diagnostics rule stands (pipe
test: stdout redirect must not capture the error line).

## Q3 (lesson 14.3)

· 14.3 Fix [B] — fix line + timing.**
```text
format!("wc-lite {}", env!("CARGO_PKG_VERSION"))
```
Inside a cargo package this expands at compile time from
`Cargo.toml`; the new version appears only after a rebuild with
the bumped manifest (stale binaries keep the old string — probed
shape: scratch `env!("CARGO_PKG_VERSION")` under cargo prints the
manifest version). The `SNIP:OK` hardcode passes the snippet
harness precisely because it avoids the cargo env — name that
trade-off to pass.

## Q4 (lesson 14.4)

· 14.4 Write-3 [A] ★ — model (3 sentences).**
"(1) `GET /users/nope` returns 400 Bad Request with body
`Invalid URL: Cannot parse nope to a i64` (probed) and the handler
never runs — axum's `Path<i64>` extractor rejects before dispatch.
(2) Unlike Express, where `req.params.id` is always a string and
your handler always executes (validation is your job), a typed
extractor makes parse failure a framework rejection. (3) Your
handler code only ever sees values that already parsed — domain
rules (e.g. negative ids, probed 200 for `/users/-3`) are still
yours to enforce."

## Q5 (lesson 14.5)

· 14.5 MCQ [B] ★ — C.**
Only `query!`/`query_as!` macros check SQL against a live schema
(or `.sqlx` offline cache) at compile time. `query()`/`query_as()`
(A/B) are runtime-checked strings — the lesson's headline applied
to its own snippet is the trap (see §1, 14.5). Bonus discriminator
for oral follow-up: Postgres placeholders are `$1…`, not `?`.

## Q6 (lesson 14.6)

· 14.6 Predict [A] ★ † — (true, false, false); not safe direct.**
`verify_pw` correct→`true`, wrong→`false`, garbage PHC→`false`
(companion assertions; outside-probe tuple recorded in Appendix
A). Stored hash contains no plaintext substring (PHC string with
salt). Direct call in an async handler: **unsafe-by-blocking** —
argon2 at default params is synchronous CPU/memory-hard work
(probe-timed; tens-to-hundreds of ms class) occupying a tokio
worker thread — probed one `hash_pw` at 715 ms on this host in
the debug build (params `m=19456,t=2,p=1` visible in the PHC
string; release will be faster but remains a blocking-class
cost per login); production shape is
`tokio::task::spawn_blocking(move || hash_pw(&pw)).await` (and
`verify_pw` likewise), plus returning typed errors instead of
`hash_pw`'s internal `.expect` panic.

## Q7 (lesson 14.7)

· 14.7 Fix [B].**
```text
if std::fs::metadata(path)?.len() == 0 { return Ok(0); }
let file = std::fs::File::open(path)?;
```
Probed on this Windows host: unguarded empty → `Ok(0)` (Windows
tolerates the zero-length map), `"ER"→Ok(0)`, `"ERRERR"→Ok(2)`,
`"ok ERR fine ERR!"→Ok(2)`. The guard's value is POSIX
portability: there, `Mmap::map` on len 0 errors (zero-length
mapping invalid), so unguarded code is `Err` on Linux CI and
`Ok(0)` at home — a platform-divergent bug tests on one OS
cannot catch. (Metadata-then-open has a TOCTOU flavour; cleaner
portable form: open the `File`, check `file.metadata()?.len()`
before mapping — same guard, one handle.)

## Q8 (lesson 14.8)

· 14.8 Write-3 [A] ★ — model (3 sentences).**
"(1) Use `tokio::signal::ctrl_c()` (and `unix::signal` SIGTERM
behind `#[cfg(unix)]` where needed) — it works on Windows
consoles and Unix alike, unlike `signal-hook` iterators (Unix) or
raw `std::os::fd` handles. (2) `#[cfg]` guards only the
platform-specific signal/handle imports; shutdown logic (stop
accepting → drain → flush → exit 0) is shared. (3) Verify both
cfgs on this host with `cargo check --target
x86_64-unknown-linux-gnu` (target installed here; probed both
targets compile) plus host `cargo check` — 14.8's bare-host-check
instruction cannot see the unix branch."

## Q9 (lesson 14.9)

· 14.9 MCQ [A] — B.**
Probed verbatim (standalone bin and repo-verifier lib mode):
first failure `cannot find macro println in this scope`; behind
it, no-global-allocator, missing `#[panic_handler]`, unwinding
unsupported, and `fn main` needs std's lang item (real embedded
bins use `#![no_main]` + panic handler + allocator). `extern
crate alloc;` gives `alloc::vec::Vec`, not std macros (C wrong).
The lesson's own comment concedes the harness compiles it "WITH
std" — the `SNIP:OK` marker is therefore false (§1, 14.9).

## Q10 (lesson 14.10)

· 14.10 Predict [B] † — values, 5, trap, trap.**
Node-executed against companion pkg: `greet("ada")→"hello, ada"`,
`add(2,3)→5`, `greet(7)` throws `RuntimeError: unreachable`
(wasm trap — JS callers get no friendly TypeError and no partial
value), `add(2147483647,1)` traps `unreachable` in the debug
build (overflow panic lowers to unreachable in wasm; release
wraps). Passing numbers/ids rather than strings across the seam
avoids both the copy cost and this whole failure class.

## Q11 (lesson 14.11)

· 14.11 Fix [B] ★ — model fix.**
Project Pages: use `<base href="./">` (or `trunk build
--public-url ./` / `/rust-demo/`). Reason: Pages project sites
serve under the `/rust-demo/` subpath, so root-absolute `/`
resolves assets outside the repo path → 404. `/` is correct only
for a user/root site. (Vite `base: './'` analogue — the JS
instinct the lesson overrides.)

## Q12 (lesson 14.12)

· 14.12 Write-3 [A] — model (3 lines).**
Target: Cortex-M0 ⇒ `thumbv6m-none-eabihf` (not 14.12's
M4F/M7 `thumbv7em-none-eabihf` — match the board or `cargo check`
lies). No-hardware first proof: `cargo check --target
thumbv6m-none-eabihf` green (catches std/alloc leakage).
End-to-end proof: flash via probe-rs (`cargo embed`/probe-rs run)
and capture one `defmt::info!` line (with `defmt-rtt` logger
installed) in targed output/README log.

