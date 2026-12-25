# Unit 6 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 6.1)

B.** Contained references must live at least as long as `'a` (J51).

## Q2 (lesson 6.2)

B.** `for<'a>` = standing order for *every* lifetime (J52), vs elision
    fixing one.

## Q3 (lesson 6.3)

A-fix:** `trait Lending { type Item<'a> where Self: 'a; fn next_ref(&mut self) -> Option<Self::Item<'_>>; }`
    — without `where Self: 'a`, the trait is rejected because `Item<'a>` may
    outlive `Self` (6.3 Try-it).

## Q4 (lesson 6.4)

A (`go HELLO!`).** `Token` is in the sealed set (impl'd inside the crate);
    `"hello".shout()` works because `Shout` is in scope via the extension trait
    (J54, 6.4 gotcha).

## Q5 (lesson 6.5)

B.** HashMap *iteration/Debug order* is unspecified — the safe assertions
    are about contents (`len`, lookups), not printed order. Trailing comma is
    explicitly allowed by the `$(,)?` tail in `kv!` (6.5).

## Q6 (lesson 6.6)

A.** Derive adds impls (autocopy, J18); attribute rewrites the item
    (`#[tokio::main]`, `#[test]` — 6.6 checkpoint).

## Q7 (lesson 6.7)

A (`4 [9, 9, 9] len=3`).** `square(2) = 4` at compile time; `fill(9)`
    overwrites all three slots at runtime; `len()` is the type's `N = 3`
    (J57). `const fn` called at runtime is fine — "same code" (6.7 Idea).

## Q8 (lesson 6.8)

B.** Feature = Cargo.toml opt-in switch; `debug_assertions` = build-profile
    fact (J58, 6.8 checkpoint).

## Q9 (lesson 6.9)

B.** Each impl's future is a different opaque type (J59) — there is no
    single instruction card for the vtable (J14).

## Q10 (lesson 6.10)

B.** First poll: flag `false→true`, returns `Pending` (cook not done, bell
    not yet rung — J60). Second poll: `Ready(42)`.

## Q11 (lesson 6.11)

B.** Per the lesson: no stable std `Stream` — `futures`/`tokio-stream`
    provide it (J61). (Version caveat: §4.)

## Q12 (lesson 6.12)

B (three lines, five items):**
    ```text
    (1) dereference a raw pointer · (2) call an unsafe fn/method
    (3) access/modify static mut · (4) implement an unsafe trait
    (5) access a union field
    ```
    (6.12 checkpoint verbatim — creating a raw pointer or *defining* an
    `unsafe fn` are not themselves on the list.)

## Q13 (lesson 6.13)

B.** Casts/creation safe; dereference is op #1 (J62/J63).

## Q14 (lesson 6.14)

A-fix:** write before you promise:
    ```text
    let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
    slot.write(42);
    println!("{:?}", unsafe { slot.assume_init() });
    ```
    The SAFETY comment is load-bearing: `assume_init` on unwritten memory is UB
    (J64). `Option<i32>` would be the safe-memory alternative here.

## Q15 (lesson 6.15)

A (`1 2`).** Each `bump()` adds 1 through the raw pointer + `UnsafeCell`
    (the 2024-sanctioned spelling, 6.15). Deny-by-default blocks *references*
    (`&COUNTER`), not the `&raw mut` route the lesson uses.

## Q16 (lesson 6.16)

A:**
    ```text
    fn render_all<T: Render>(items: &[T]) -> Vec<String> {
        items.iter().map(|i| i.render()).collect()
    }
    ```
    Trade-off to say out loud (gate intent): generic = one stamped copy per
    type, no mixing types in one slice; `dyn` = one code path, mixed types
    allowed, tiny per-call card-lookup cost (J14/J16). **Choices, not just syntax.**

**Coverage check:** formats used — MCQ ×24, Predict ×22, Fix ×10, Write-3 ×10
(≥1 per heading, all 66 headings). Difficulty — B ×48, A ×18. The A items are
clustered exactly where §3 says learners quit (4.9, 4.21, 4.23, 5.6–5.7,
5.10–5.11, 6.2–6.3, 6.9–6.10, 6.14, 6.16/appendix gate) — intended: stretch
items are labelled so a miss doesn't feel like failure.

---

