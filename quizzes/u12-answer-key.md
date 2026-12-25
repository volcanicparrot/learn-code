# Unit 12 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 12.1)

**
```text
let toks: Vec<&str> = input.split_whitespace().collect();
if toks.is_empty() { return Err(TempErr::Empty); }
if toks.len() != 2 { return Err(TempErr::BadUnit(input.trim().into())); }
let n: f64 = toks[0].parse().map_err(|_| TempErr::BadNumber(toks[0].into()))?;
if !n.is_finite() { return Err(TempErr::BadNumber(toks[0].into())); }
```
Probe of the starter: `"NaN c"` → `Ok("NaNF")`, `"inf c"` → `Ok("infF")`, `"100 c extra"` → `Ok("212.0F")`, `"100c"` → `Err(BadUnit("missing"))`. Token-count-first ordering fixes the misattributed error; `is_finite` closes the f64 parse hole (`"1e3 c"` remains legitimately accepted). ★

## Q2 (lesson 12.2)

**
```text
println!("{} {} {}",
    text.split_whitespace().count(),
    text.chars().count(),   // wc -m (chars)
    text.len());            // wc -c (bytes)
```
Output: `2 13 15` (probe-verified: é/ö are 2-byte chars; `\r` counts as a char/byte).

## Q3 (lesson 12.3)

B.** `summarize` `continue`s past both bad rows and returns only `HashMap<String, i64>` — the skipped count is unrepresentable without changing the signature (the Build checkpoint implicitly requires that redesign; the lesson never says so).

## Q4 (lesson 12.4)

**
```
net: 2
db: 1
```
Probe-verified (distinct counts → fully determined). **No**, it would not be stable with tied counts: probe across 6 runs rotated `db/io/net` orders (all `2`) because HashMap iteration order feeds a count-only sort with no tiebreak. ★

## Q5 (lesson 12.5)

**
```text
println!("{cat}: {}{}.{:02}",
    if cents < 0 { "-$" } else { "$" },
    cents.unsigned_abs() / 100,
    cents.unsigned_abs() % 100);
```
Probe-verified formatting: `1299 -> $12.99`, `-450 -> -$4.50`, `5 -> $0.05`, `0 -> $0.00`. (Beware `div_euclid`/`rem_euclid` on negatives: `-1299` → `-13` + `1` ⇒ `-13.01` — wrong sign placement.)

## Q6 (lesson 12.6)

**
```text
if amt <= 0 { return Err(BankErr::BadAmount(amt)); }
self.cents = self.cents.checked_add(amt).ok_or(BankErr::Overflow)?;
Ok(())
```
Probe of the starter's unchecked version: transfer into a maxed account panics *after* debiting (`a=9`, `b=i64::MAX` unchanged) in debug, and wraps to a negative balance in release — "atomic-or-nothing" and "never negative" both fail. `checked_add` on *both* the debit-credit pair (or pre-checking the credit side before `withdraw`) is the invariant-preserving shape. ★

## Q7 (lesson 12.7)

A.** `list.get_mut(idx)` → `None` (out of bounds) and `Some(line)` not starting with `"open|"` (already done) both fall into `_ => false`. The caller cannot distinguish "no such task" from "already completed" — the typed-error promise in the Idea line is not kept by a `bool`.

## Q8 (lesson 12.8)

** `words=801` (probe-verified running the starter verbatim; probe also showed 9 chunks). Why not 900: `"the quick … dog".repeat(100)` concatenates without a trailing space, merging `dog`+`the` into `dogthe` at all 99 seams — 900 − 99 = 801 tokens. ★ The lesson never states the expected total.

## Q9 (lesson 12.9)

**
```text
let client = reqwest::Client::new();
let sem = Arc::new(Semaphore::new(8));
let futs = urls.iter().map(|url| {
    let (client, sem) = (client.clone(), sem.clone());
    async move {
        let _permit = sem.acquire_owned().await.unwrap();
        match timeout(Duration::from_secs(5), client.get(*url).send()).await {
            Ok(Ok(resp)) => println!("{url} -> {}", resp.status()),
            Ok(Err(e)) => eprintln!("{url} failed: {e}"),
            Err(_) => eprintln!("{url} timed out"),
        }
    }
});
futures::future::join_all(futs).await;
```
(FRAG — reqwest/futures wiring per the lesson's Build note; not compiled in this review.) The starter's plain `for … await` is sequential despite the "concurrently" Idea line. Note the 5 s timeout still covers only `send()`, not body reads.

## Q10 (lesson 12.10)

**
```text
tokio::select! {
    conn = listener.accept() => { let (sock, _) = conn?; tokio::spawn(echo(sock)); }
    _ = tokio::signal::ctrl_c() => break,
}
```
As an accept-loop head inside `loop { … }`. The lesson's code has no signal handling at all (§1/§12.10); `conn?` here still propagates accept errors — a production loop would log-and-continue, which is a fine discussion point.

## Q11 (lesson 12.11)

B.** Probe of the starter's `parse` verbatim: `"circle -1" -> Ok(3.141592653589793)`, `"square -2" -> Ok(4.0)`, `"circle NaN" -> Ok(NaN)`. Negative and non-finite dimensions are accepted; no `BadNumber` fires because `-1`/`NaN` parse fine as `f64`. ★

## Q12 (lesson 12.12)

**
```
1024.0 KiB
16384.0 PiB
```
Probe-verified (with the `n ->` prefix in the probe). `1_048_575` is 1023.999… KiB: the promotion loop stops below 1024.0, then `{:.1}` rounds the display up to `1024.0` instead of promoting to MiB. `u64::MAX` exhausts the 6-entry unit table at PiB. ★

## Q13 (lesson 12.13)

** `x == i32::MIN`: C's `-x` overflows `int` (UB), so the "checked" name is false advertising. Honest wrapper:
```text
pub fn checked_abs(x: i32) -> Option<i32> {
    let v = x.checked_abs()?;
    // SAFETY: v >= 0 fits i32; abs_int is pure and total on non-negative inputs.
    Some(unsafe { abs_int(v) })
}
```
(Or simply return `x.checked_abs()` and delete the FFI — a legitimate answer if the point is the guard.)

## Q14 (lesson 12.14)

**
```text
.route("/users/{id}", get(|Path(id): Path<i64>, State(pool): State<Pool>| async move {
    sqlx::query("SELECT id, name FROM users WHERE id = ?").bind(id).fetch_optional(&pool).await
}))
```
Probe on axum 0.8.9: `"/users/:id"` **panics at router construction** ("Path segments must not start with `:`… use `{capture}`"); `"/users/{id}"` answers `200` with `id=7` for `/users/7`. The `?` bind (vs formatting SQL) is what the checkpoint greps for. ★

## Q15 (lesson 12.15)

A.** wasm-bindgen marshals `&str`/`String` by copying across the boundary (allocating on the other side); JS never retains a Rust reference, and simple conversions need no `unsafe`. Pure logic like `greet` is also callable from native `cargo test`.

## Q16 (lesson 12.16)

** Probe-verified (`--crate-type lib`, edition 2024): **E0425** "cannot find type `String` in this scope" and **E0599** "no method named `to_string` found for reference `&'a str`". Fix: `alloc::string::String` + `alloc::borrow::ToOwned` (with `extern crate alloc;`) — `core`'s prelude has neither. ★

---

