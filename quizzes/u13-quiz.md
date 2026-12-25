# Unit 13 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u13-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 13.1)

— MCQ [B] ★.** Your candidate's CLI does age intake with 13.1's
`parse_age` (`trim` → empty check → `parse::<u32>` → `u8::try_from`,
distinct "not a number" vs "age out of range" messages). On the whiteboard
he fills the row for `"+21"`, `"1_0"`, `"0x10"`, `"-1"`. Which row is right?

A. `"+21"→Err(not a number)`, `"1_0"→Ok(10)`, `"0x10"→Ok(16)`,
`"-1"→Err(age out of range)`
B. `"+21"→Ok(21)`, `"1_0"→Ok(10)`, `"0x10"→Err(not a number)`,
`"-1"→Err(age out of range)`
C. `"+21"→Ok(21)`, `"1_0"→Err(not a number)`, `"0x10"→Err(not a number)`,
`"-1"→Err(not a number)`
D. All four are `Err(age is required)`

## Q2 (lesson 13.2)

— Predict [A] ★ †.** Whiteboard, no compiler: 13.2's `main` runs on
`data = [3, 1, 4, 1, 5, 9, 2, 6]` (evens via `filter`, `total` via `sum()`
over `data.iter()`, `(small, big)` via `partition(|n| *n < 5)`, `joined`
via `map(to_string).join(",")`). Write the exact stdout line. I will then
ask you to reproduce it with the turbofish form instead of the annotation.

## Q3 (lesson 13.3)

— Fix [B] ★.** Your candidate demos this borrow gauntlet item and
calls it "just an alias, like Java":

```text
let mut s = String::from("hello");
let head = &s[0..2];
s.clear();
println!("{head}");
```

Name the error code and the message's first clause, then give the minimal
fix that keeps the print working. One sentence on why the Java instinct
fails here.

## Q4 (lesson 13.4)

— Write-3 [A] ★.** In exactly 3 sentences: (1) verdict on this
design — `trait Handler { fn handle<T>(&self, x: T); }` stored as
`Vec<Box<dyn Handler>>` for a plugin registry; (2) the compiler-level
reason it cannot work, with the error code; (3) your redesign that keeps
runtime registration *and* a generic internal API.

## Q5 (lesson 13.5)

— MCQ [B] ★.** A JS-heavy candidate writes your async service.
Which pairing can he defend line-by-line?

A. A Rust future starts running when created, like a JS `Promise`
executor; `Pending` without a wake is busy-loop re-polled;
`std::future::block_on` drives it in std.
B. A Rust future that hits `Pending` panics unless woken; a
`MutexGuard` held across `await` fails *at the await line*.
C. An unpolled Rust future runs its body on drop; JS async functions
are lazy exactly like Rust futures.
D. A JS `Promise` executor runs synchronously at construction; a Rust
future is inert until polled; `Pending` with no wake ever registered
hangs because nothing re-polls it.

## Q6 (lesson 13.6)

— Predict [A] ★ †.** Candidate's error enum compiles in his head:

```text
#[derive(Debug)]
enum StoreErr { Missing(String), Io(std::io::Error) }
impl std::error::Error for StoreErr {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { StoreErr::Io(e) => Some(e), StoreErr::Missing(_) => None }
    }
}
impl From<std::io::Error> for StoreErr {
    fn from(e: std::io::Error) -> Self { StoreErr::Io(e) }
}
fn main() {
    let e: StoreErr = std::fs::File::open("nope.txt").unwrap_err().into();
    println!("{}", e);
}
```

Predict: compiles, or fails — give the error code and the trait the
compiler says is missing. Which of the three impls present would he
wrongly blame first in an interview?

## Q7 (lesson 13.7)

— Fix [B].** Candidate's recorded teach-back contains: "`String`
assignment copies the text like a Java `int`, and `&s` hands the callee
ownership so it can modify the original." Rewrite his two sentences
correctly (≤2 sentences), naming move, shared borrow, and mut borrow
precisely. This is scored 0–2 on the 13.7 rubric: what does a 2 require
that the original lacks?

## Q8 (lesson 13.8)

— Write-3 [A].** Candidate: "`cargo test` is green — code review
done." Write the 3 lines you put in `REVIEW.md`: three commands
`cargo test` does not run for him, exact flags, and what each turns red
that tests leave green. Line 3 must name where the evidence lives.

## Q9 (lesson 13.9)

— MCQ [B] ★.** Kata 1 (CSV summariser), first attempt:
`line.split(',').collect()`. Hidden tests include quoted fields. On
`a,"b,c",d` and on quoted-fields generally, which prediction is correct?

A. 4 fields — `["a", "\"b", "c\"", "d"]`; naive split breaks quoted
commas, so the spec must either adopt a real CSV decision or scope
quotes out explicitly.
B. 3 fields — `split` respects quotes; kata gate met if his tests pass.
C. Compile error — `split` requires a `char` pattern.
D. 3 fields in Rust but 4 in JS `split(',')` — a language difference.

## Q10 (lesson 13.10)

— Predict [A] ★ †.** 30-second diagnosis, clock running:

```text
enum Mode { On, Off }
fn describe(m: Mode) -> &'static str {
    match m { Mode::On => "on" }
}
fn main() { println!("{}", describe(Mode::Off)); }
```

Predict: compiles or fails (primary error code), and quote what the
compiler's first diagnostic/note tells you to do. Name the protocol step
this tests.

## Q11 (lesson 13.11)

— Fix [B] ★.** Candidate's portfolio README states: "We yanked
v0.1.1 and deleted it from crates.io, so every user's old lockfile
automatically updated to v0.1.2." Rewrite the claim correctly (≤2
sentences) and name the consumer command that actually moves a lockfile.
Why does this sentence, as printed, worry me as a hiring manager?

## Q12 (lesson 13.12)

— Write-3 [A] ★.** I am your portfolio defence panel. Write the
3-line opening skeleton of *your* defence: (1) problem in one line with
a measured pain; (2) the one design choice (dispatch, errors, or
concurrency) you will defend hardest, with its cost; (3) one honest
limitation with checkable evidence (bench number, bug, or missing test).
Each line needs a noun I can verify.

#### Unit 15 — Graduation

