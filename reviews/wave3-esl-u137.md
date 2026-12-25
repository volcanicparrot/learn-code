# Wave 3 ESL Review — Units 1, 3, and 7 (B1 Spanish Speaker)

Reviewer persona: a 31-year-old native Spanish speaker, B1 English,
software-curious, strong mathematics background, reading this Rust course
in English. I understand numbers, logic, and symbols well. My walls are:
idioms, phrasal verbs, culture-bound metaphors, untranslated jargon,
false-friend words from Spanish, and long nested sentences.

Files read completely:

- `rust/lessons/u1-foundations.md` — Units 1.1 to 1.24 (24 lessons).
- `rust/lessons/u3-ownership.md` — Units 3.1 to 3.20 (20 lessons).
- `rust/lessons/u7-ecosystem.md` — Units 7.1 to 7.16 (16 lessons).

Files skimmed for promises and level:

- `rust/LESSONS.md` — introduction, "How to use a lesson", and lesson map.
- `rust/README.md` — roadmap promises, time estimates, and rules.

Counts (checkable by search in this file):

- Language-log entries in section 1: count 58
  (3 promise entries + 19 for Unit 1 + 20 for Unit 3 + 16 for Unit 7).
- Checkpoint-upgrade items in section 2.1: count 60
  (24 + 20 + 16, one item for every lesson heading in Units 1, 3, 7).
- Answer-key entries in section 2.2: count 60, same numbers C01 to C60.
- Glossary gaps in section 3: count 20.
- Top-10 fix list in section 4: count 10.

Tags used in section 1: [FF] = false friend with Spanish,
[CM] = culture-bound metaphor, [PV] = phrasal verb or slang verb,
[LONG] = long or nested sentence, [JARGON] = Rust/English term used
before a plain definition. "Define once" in a rewrite means: keep the
Rust term, then give its plain meaning in the same sentence, only the
first time.

No lesson files were edited. This report only proposes text.

---

## 1. Language log

### 1.0 Promises in LESSONS.md and README.md (skimmed)

Entry P1 — "Don't binge" and "stubs are red / green = you own it" [PV][CM]

- Location: `rust/LESSONS.md` lines 3–10 and 31–35.
- Quote: "Don't binge: do a lesson, type the code, pass the checkpoint,
  *then* move on." and "stubs are red on purpose; green = you own it".
- Why it blocks: B1 English does not give me "binge" (do too many at
  once, like eating too much), "stub" (empty practice code), or "you
  own it" (you can do it alone, without help). Red/green for fail/pass
  is a school metaphor, not explained.
- Plain rewrite: "Do not do many lessons in one day. Do one lesson,
  type the code, answer the checkpoint, then go to the next lesson."
  And: "At first the practice tests fail (red). When all tests pass
  (green), you can do the task alone."

Entry P2 — "your fingers learn, your eyes don't" [CM]

- Location: `rust/LESSONS.md` lines 21–22.
- Quote: "You may paste the *folder commands*; type the Rust code
  yourself — your fingers learn, your eyes don't."
- Why it blocks: a literal B1 reading says fingers and eyes learn like
  people. The contrast is a joke about muscle memory; I must guess it.
- Plain rewrite: "You may copy-paste the folder commands. Type the
  Rust code yourself. Typing the code helps your memory more than
  only looking at it."

Entry P3 — "gated by can you do it unaided" [LONG][JARGON]

- Location: `rust/README.md` lines 33–35.
- Quote: "Phases are gated by *can you do it unaided*, not by the
  calendar — do not advance on a failed gate."
- Why it blocks: "gated", "unaided", "advance", "failed gate" are four
  abstract words in one sentence. "Unaided" (without help) is B2/C1.
- Plain rewrite: "To finish a phase, you must do the tasks alone,
  without help. Do not go to the next phase if you cannot do them
  alone. The date is not important."

### 1.1 Unit 1 — Foundations (1.1–1.24)

Entry L1.01 — every lesson: "Gotcha" and "(try it before peeking)" [PV][JARGON]

- Location: `rust/lessons/u1-foundations.md`, all 24 lessons; first at
  line 37 and line 41.
- Quote: "**Gotcha:** PowerShell prints red `NativeCommandError` noise
  for cargo's stderr *even on success*" and "**Quick check** (try it
  before peeking):".
- Why it blocks: "gotcha" is American slang for a hidden problem or
  trap; it is not in school English. "Peeking" means looking quickly
  and secretly, usually at an answer you should not see yet. These two
  words repeat after every lesson, so the barrier repeats 24 times.
  Note: later "peek" returns in Unit 3 with a different job (see L3.13).
- Plain rewrite (define once at unit start): "Gotcha = a hidden
  problem. Read this before you start." And: "Quick check (answer
  first; do not look at the answer yet):".

Entry L1.02 — "stderr noise", "judge by `Finished`" [JARGON]

- Location: Unit 1.1, line 37.
- Quote: "PowerShell prints red `NativeCommandError` noise for cargo's
  stderr *even on success* — judge by `Finished …`."
- Why it blocks: three problems in one line. "Noise" here means extra
  unwanted text, not sound. "Stderr" is used before definition
  (see glossary G6). "Judge by" is a phrasal verb meaning "decide
  from".
- Plain rewrite: "PowerShell often prints red error text
  (`NativeCommandError`) from cargo, even when cargo finished well.
  Stderr = the second output channel, for error messages. To know
  the result, look for the word `Finished`. That word means success."

Entry L1.03 — "entry point", "interpolates", "placeholder, positional" [JARGON]

- Location: Unit 1.2, line 73 and code comment line 80.
- Quote: "`fn main()` is the entry point. `println!("…")` prints a
  line; `{name}` interpolates variables." Comment: "{} placeholder,
  positional".
- Why it blocks: "entry point", "interpolate", "placeholder", and
  "positional" are all B2/C1 or technical words. A B1 reader can
  follow the example output but not the explanation words.
- Plain rewrite: "`fn main()` is the first function. The computer
  starts the program there. `println!` prints one line. `{name}` puts
  the value of the variable `name` inside the text. `{}` is an empty
  place (a placeholder). The values go into the empty places in order:
  first value to first place, second value to second place."

Entry L1.04 — "binds a name", "immutable by default", "by design" [LONG][JARGON]

- Location: Unit 1.3, lines 127 and 139.
- Quote: "`let x = 5;` binds a name. Variables are **immutable** by
  default — reassignment is a compile error (E0384), by design."
  Gotcha: "type is inferred from the value — no annotation needed for
  literals."
- Why it blocks: "bind" (connect a name to a value), "immutable"
  (cannot change; Spanish "inmutable" helps, but the word is new in
  English), "reassignment", "by design" (on purpose, in the language
  rules), "inferred", "annotation", and "literal" all arrive in two
  short lines. Too many new words at once.
- Plain rewrite: "`let x = 5;` makes a name `x` for the value 5.
  A name connected to a value is called a binding. By default you
  cannot change the value of a binding. Immutable (define once) =
  cannot change after the `let`. If you write `x = 6;`, Rust stops
  with error E0384. Rust stops you on purpose. Rust decides the type
  from the value: for `5`, the type is a number type (see 1.7). You
  do not need to write the type yourself. A literal (define once) =
  a value written directly in code, like `5` or `"hi"`."

Entry L1.05 — "`let mut x` opts into mutation" [PV][JARGON]

- Location: Unit 1.4, line 180.
- Quote: "**Idea:** `let mut x` opts into mutation. Same box, new
  values, type fixed forever."
- Why it blocks: "opt into" is a phrasal verb (choose to allow).
  "Mutation" is a noun from "mutate" (change). "Box" for a variable
  is a metaphor from the unit introduction; I can follow it, but
  "same box, new values, type fixed forever" packs three ideas into
  one fragment with no verbs.
- Plain rewrite: "`let mut x` allows you to change the value later.
  Mutable (define once) = can change. Mutation = a change of value.
  The variable keeps the same type (for example, always a number),
  but it can hold new values of that type."

Entry L1.06 — "shadowing", "hiding the old", "no unshadow" [CM][JARGON]

- Location: Unit 1.5, lines 229 and 244–245.
- Quote: "a second `let x = …` creates a *new* binding hiding the
  old — and may change type. Shadowing ≠ mutating." Gotcha: "the old
  binding is unreachable after shadowing — no “unshadow”."
- Why it blocks: "shadow" as a verb (a shadow covers light) is a
  metaphor for code. "Unshadow" is an invented word; a B1 reader
  searches for it. "Unreachable" is also hard.
- Plain rewrite: "Shadowing (define once) = write `let` again with
  the same name. The second `let` makes a new variable with that
  name. The new variable covers the old one. After this line, you
  cannot use the old variable. There is no undo word. The new
  variable can have a different type. Shadowing is not mutation:
  mutation changes one variable; shadowing makes a new variable."

Entry L1.07 — "sticky note", "photocopied", "treasure chest" [CM]

- Location: Unit 1.6, lines 292–294 and checkpoint line 305.
- Quote: "a `const` is a sticky note: the value gets photocopied at
  every use. A `static` is one shared treasure chest in the middle
  of the room". Checkpoint answer: "(inlined copies vs one shared
  cell)".
- Why it blocks: the pictures are nice for a native reader but carry
  the whole meaning. A B1 reader must know sticky notes, photocopiers,
  and treasure chests, then translate the picture back to memory.
  "Inlined" and "cell" in the checkpoint answer are undefined.
- Plain rewrite: "`const` (define once) = a name for a value that
  never changes. Each time you use a `const`, Rust copies its value
  into your code at that place. `static` = one value at one place
  in memory. All uses of a `static` name read that same one place.
  Checkpoint: `const` = a copy at each use. `static` = one shared
  place."

Entry L1.08 — "backpack", "negative marbles", "sticking `u8` on the
end", "pinned", "truncates silently" [CM][LONG]

- Location: Unit 1.7, lines 345–350 and 364.
- Quote: "a number box (backpack) has a size. `u8` is a tiny backpack
  holding 0 to 255 … `i`-backpacks can also hold negative marbles,
  `u`-backpacks only zero and up … sticking `u8` on the end
  (`42u8`) picks the exact backpack." Gotcha: "`as` truncates
  silently".
- Why it blocks: the backpack/marble picture is long (five lines)
  and a B1 reader must hold the picture and the real types at once.
  "Pinned" (code comment line 356) and "truncates silently" need
  definitions. My maths helps with 0–255; the English picture hurts.
- Plain rewrite: "Integer types (define once: whole numbers, no
  decimal part) have a size and a range. `u8` can hold whole numbers
  from 0 to 255. Unsigned (define once) = zero and positive numbers:
  types `u8` to `u128` and `usize`. Signed (define once) = also
  negative numbers: types `i8` to `i128` and `isize`. A plain `42`
  gets type `i32` (Rust chooses this default). Write `42u8` to choose
  `u8` yourself. The part at the end, `u8`, is called a suffix.
  `as` changes a number to another type and cuts off extra size
  (truncate, define once = cut, lose data) with no warning. Example:
  `300u16 as u8` gives 44, not 300. Prefer `try_into()` here; it
  reports an error instead of cutting (defined in 1.12)."

Entry L1.09 — "never `==` computed floats — use an epsilon" [JARGON]

- Location: Unit 1.8, line 397.
- Quote: "**Gotcha:** `NaN == NaN` is `false`; never `==` computed
  floats — use an epsilon."
- Why it blocks: "epsilon" is never defined; in English class it is
  unknown (in maths I know ε, but B1 English does not teach it).
  "Computed floats" also needs a plain form. The instruction is
  important but unusable without the definition.
- Plain rewrite: "`NaN` (not a number) is not equal to itself:
  `NaN == NaN` gives `false`. For decimal results, do not test
  `a == b` directly. Two results can differ by a tiny amount and
  still be "the same" for your program. Epsilon (define once) = a
  very small number you choose, for example `0.000001`. Test
  `a - b` is between `-epsilon` and `epsilon`."

Entry L1.10 — "destructure", "repeat-value init (needs Copy)" [JARGON]

- Location: Unit 1.11, lines 491 and 496–497.
- Quote: "**Do it now:** destructure a `(String, u32)` pair;
  `[0; 3]` vs `[String::new(); 3]`". Comment: "repeat-value init
  (needs Copy)".
- Why it blocks: "destructure" is used in the task before it is
  explained anywhere. "Copy" is a Unit 3 word used here in a comment
  with no definition. "Pair" is easy, but the task word is the wall.
- Plain rewrite: "Split a tuple into separate variables. This action
  is called destructuring (define once). Example:
  `let (name, age) = pair;` gives you `name` and `age`. `[0; 3]`
  makes three copies of `0`. This works only for types that Rust can
  copy automatically. `Copy` types are defined in Lesson 3.2; numbers
  are `Copy`, `String` is not."

Entry L1.11 — the overflow sentence [LONG][JARGON]

- Location: Unit 1.12, lines 519 and 530–532.
- Quote: "**Idea:** debug arithmetic overflow **panics**; release
  wraps. *Literal* overflow is compile-denied. `as` is lossy; prefer
  `TryFrom`." Gotcha: "release wrapping is silent data corruption —
  use `checked_`/`saturating_`/`wrapping_` on purpose."
- Why it blocks: one sentence carries six new ideas: debug, release,
  overflow, panics, wraps, literal, compile-denied, lossy. A B1
  reader cannot parse it in one pass. "Lossy" (loses information) is
  another undefined adjective.
- Plain rewrite (four short sentences): "Overflow (define once) =
  a number is too big for its type. In a debug build (the normal
  build while you learn), overflow stops the program with a panic
  (define once: the program stops and prints an error). In a release
  build (the fast build for finished programs), overflow wraps: the
  number starts again from the smallest value, with no error message.
  That is usually wrong data, with no warning. If the big number is
  written directly in code (a literal, like `300u8`), Rust refuses
  the program before it runs. Use `checked_add` to get an error value
  instead of a panic. Use `as` only when losing data is acceptable."

Entry L1.12 — the river and bucket for `read_line` [CM][LONG]

- Location: Unit 1.13, line 555 (one very long Idea paragraph).
- Quote: "Picture: the keyboard is a river of letters; `read_line`
  catches one line (up to Enter) and pours it into your `String`
  bucket — it *adds* to what's there, so the bucket must be `mut`
  … Enter leaves an invisible newline stuck on the end — `.trim()`
  takes it off."
- Why it blocks: this is the longest sentence cluster in Unit 1, and
  it blends three metaphors (river, bucket, stuck boot) with four
  technical facts (appends, `&mut`, newline, `Ok`). A B1 reader loses
  the facts inside the picture.
- Plain rewrite (no picture; facts first): "`read_line` reads one
  line from the keyboard, up to and including Enter. It appends the
  line to your `String`: it adds the new text after the old text.
  So the `String` must be mutable (`mut`), because the function
  writes into it. Enter adds a hidden newline character (`\n`) at
  the end. `trim()` removes spaces and newline characters from the
  start and end of the text."

Entry L1.13 — "doesn't block", "spin forever", "piped input" [PV][JARGON]

- Location: Unit 1.14, lines 611 and 631.
- Quote: "at end-of-input `read_line` returns `Ok(0)` — doesn't block
  or error. Loops must break on 0 or they spin forever on piped
  input." Checkpoint: "`Ok(0)` means? *(EOF — break)*".
- Why it blocks: "block" here means "wait and do nothing" (not a
  street block). "Spin" means repeat very fast forever (not rotate).
  "Piped" and the abbreviation "EOF" are used before definition.
- Plain rewrite: "EOF (define once) = end of file / end of input:
  there is no more text to read. At EOF, `read_line` returns `Ok(0)`.
  The program does not wait, and it does not give an error. Your loop
  must stop (`break`) when it sees 0. If the loop does not stop, it
  repeats fast, forever, and the program never finishes. This happens
  often when input comes from a pipe: another program sends text to
  your program, and then the text ends."

Entry L1.14 — "'42' wearing a muddy boot" [CM]

- Location: Unit 1.15, line 675.
- Quote: "Think of `42\n` as "42" wearing a muddy boot — trim takes
  the boot off."
- Why it blocks: a muddy boot is a culture picture (rain, farms,
  Wellington boots). It also hides the real point: `\n` is not a
  digit, so number parsing fails. A B1 reader remembers boots, not
  the newline rule. "Parse" itself is defined in the same paragraph
  ("`.parse()` translates text into a number") — good — but the boot
  sentence comes first.
- Plain rewrite: "Text from the keyboard often ends with a newline:
  `"42\n"`. The characters are `4`, `2`, and newline. `parse` accepts
  only digits (and a minus sign), so it fails on the newline. Call
  `trim()` first. `trim()` removes the newline and spaces at the
  ends, leaving clean text: `"42"`."

Entry L1.15 — "`if` yields a value; arms must agree" [JARGON]

- Location: Unit 1.16, lines 733 and 748.
- Quote: "**Idea:** `if` yields a value; arms must agree on type."
  Checkpoint answer: "The `;` turns the value into "nothing" — `()`
  — so there's nothing left to store."
- Why it blocks: "yield" in normal English means produce crops or
  give up in a contest (Spanish "rendir/ceder"); here it means "give
  a value as its result". "Arms" is a body word used for code parts
  (Spanish "brazos" misleads). "Agree on type" is abstract.
- Plain rewrite: "In Rust, `if` can give a value. The value from the
  `if` part and the value from the `else` part must have the same
  type. Both parts are called arms (define once: the two choices of
  an `if`). Example: `"big"` and `"small"` are both text, so this is
  correct. If you add `;` after the block, the value is lost: `;`
  means "finish here, value = nothing (`()`)". Then there is no
  value to store in your variable."

Entry L1.16 — "exhaustive", "forces every case", "arms shadow" [JARGON][CM]

- Location: Unit 1.17, lines 791 and 812.
- Quote: "**Idea:** exhaustive pattern matching — compiler forces
  every case." Gotcha: "arms evaluate top-to-bottom; broad early
  arms shadow later ones (warning)."
- Why it blocks: "exhaustive" is B2/C1. "Forces" sounds like physical
  force. "Shadow" returns as a verb for code, now for match arms.
  "Broad" (wide) for a pattern covering many values is unclear.
- Plain rewrite: "Exhaustive (define once) = complete: you write a
  part for every possible value. `match` requires this. If one
  possible value has no part, Rust stops with error E0004. The
  `_` part catches all other values. Rust reads the parts from top
  to bottom. If an early part catches many values, later parts for
  those values never run. Rust warns you about this."

Entry L1.17 — "falls through", "temporary rescoping" [PV][JARGON]

- Location: Unit 1.18 line 875; Unit 1.19 line 930.
- Quote: "a guard that fails *falls through* to later arms — order
  matters." And checkpoint answer: "(depends on `if let` temporary
  rescoping)".
- Why it blocks: "fall through" is a phrasal verb meaning "go to the
  next part". A B1 reader thinks of falling down. "Rescoping" is an
  invented-feeling technical noun; the checkpoint answer explains
  nothing to a beginner.
- Plain rewrite: Guard: "a guard (define once) = an extra test after
  a pattern, like `x if x > 0`. If the test is false, Rust continues
  to the next part of the `match`. The order of the parts is
  therefore important." Let chains: "A let-chain joins tests with
  `&&` (and). All tests must be true. You cannot put parentheses
  around the whole chain, and you cannot use `||` (or) there. This
  form is new in Rust 1.88 and needs edition 2024."

Entry L1.18 — loop words: "yield", "iteration", "round", "off-by-one
lives in", "consumes", "innermost", "leaves" [PV][JARGON]

- Location: Unit 1.20 line 978; 1.21 lines 1039, 1054; 1.22 lines
  1099, 1114; 1.23 lines 1149, 1165–1166.
- Quote: "`break value;` makes the loop *yield* that value";
  "`while` vs `loop`: which checks first? *(while checks before each
  iteration)*"; "off-by-one lives in `..` vs `..=`"; "`for x in v`
  consumes"; "plain `break` leaves only the innermost loop".
- Why it blocks: five different hard words in four lessons. "Yield"
  (see L1.15), "iteration" (one repetition), "round" (one repetition,
  sports word), "lives in" (is located in), "consumes" (uses up and
  destroys), "innermost" (nearest, deepest), and "leaves" (exits —
  but B1 "leave" also means "go away from a place" and "let stay").
- Plain rewrite: "`loop { break 42; }` has the value 42. `break`
  with a value stops the loop and gives that value as the result of
  the loop. Only `loop` can do this. `while` tests its condition
  before each repetition, also before the first repetition. An
  iteration (define once) = one repetition of a loop. In `0..5`, the
  end value 5 is not included; in `0..=5`, it is included. Mixing
  these two is a common error of one (off-by-one). Say the last
  value aloud before you run the code. `for x in v` moves the values
  out of `v`; after the loop you cannot use `v`. Plain `break` stops
  only the nearest loop. `break 'outer` stops the named outer loop
  and all loops inside it."

Entry L1.19 — project words: "gate", "seeded", "triage", "`dlltool`
not found", "on `PATH`" [JARGON][LONG]

- Location: Unit 1.24, lines 1219–1221 and 1249–1254.
- Quote: "on a `-gnu` Windows host the first external crate can fail
  to *link* (`dlltool.exe not found`) while `cargo check` passes —
  see `STACKOVERFLOW.md` Windows triage; fix is mingw binutils on
  `PATH`." And: "Checkpoint (Unit 1 gate)".
- Why it blocks: "gate" (a fence door used for "required test"),
  "seeded" (with a fixed starting value for random numbers),
  "triage" (medical sorting word), "link", "binutils", and "PATH"
  all arrive in the project lesson, when the learner is tired.
  "Crate" is also used here (line 1221 comment context) before a
  plain definition in Unit 1 (see glossary G12).
- Plain rewrite: "To use the `rand` crate (define once: a package of
  Rust code that other people publish), install it first:
  `cargo add rand@0.10`. Then write `use rand::RngExt;`. To choose
  random numbers with a fixed start value for practice, use the
  seeded form in `companions/data`. On some Windows computers, the
  first external crate fails at the link step (the step that joins
  code into one program) with the message `dlltool.exe not found`,
  even though `cargo check` is successful. The fix is to put the
  mingw tools folder in `PATH` (the list of folders Windows searches
  for programs). Read the Windows section of `STACKOVERFLOW.md` for
  the steps. Unit 1 gate = the list of things you must be able to do
  alone before Unit 2."

### 1.2 Unit 3 — Ownership (3.1–3.20)

Entry L3.01 — "survive the borrow checker the intended way", "outlive" [PV][LONG]

- Location: Unit 3 introduction, lines 3–5 and 11–13.
- Quote: "This unit makes you survive the borrow checker the
  *intended* way." and "a borrowed value must outlive every borrow
  of it."
- Why it blocks: "survive" (stay alive after danger) personifies the
  compiler as an enemy. "The intended way" does not say what the way
  is. "Outlive" is a compound verb (live longer than) that B1
  learners rarely meet. The whole unit's key words (owner, borrow)
  appear before plain definitions.
- Plain rewrite: "In this unit you learn to write code that Rust's
  borrow checker accepts. The borrow checker (define once) = the
  part of the Rust compiler that checks safe use of values. The
  short version: (1) Every value has exactly one owner variable.
  (2) Ownership can move to another variable. (3) Borrowing lets
  code read or change a value without becoming its owner. (4) A
  value must live longer than every borrow of it: the owner cannot
  be deleted while a borrow still exists."

Entry L3.02 — "heap value", "moves ownership", "`s` is gone" [JARGON]

- Location: Unit 3.1, lines 19–20 and 32.
- Quote: "`let t = s;` with a heap value **moves** ownership. `s` is
  gone afterwards (E0382 if used)." Gotcha: "passing a `String` to
  a fn moves it too (parameter owns it)".
- Why it blocks: "heap" is never defined in Unit 3. "Ownership"
  sounds like owning a house (Spanish "propiedad" helps a little,
  but a variable is not a person). "Gone" is vague: gone where?
- Plain rewrite: "The heap (define once) = a memory area for values
  whose size can grow, like `String` and `Vec`. A value on the heap
  has one owner (define once: the variable that controls the value
  and deletes it at the end of its life). `let t = s;` moves the
  value: `t` becomes the owner, and `s` becomes empty — you cannot
  use `s` after this line. If you use `s`, Rust stops with error
  E0382. Passing a `String` to a function also moves it: the
  parameter becomes the owner for the time of the call."

Entry L3.03 — "tuples/arrays thereof", "fn pointers duplicate
automatically" [JARGON]

- Location: Unit 3.2, lines 54–55.
- Quote: "integers, floats, `bool`, `char`, `&T`, tuples/arrays
  thereof, fn pointers duplicate automatically — both names stay
  usable."
- Why it blocks: "thereof" is formal/archaic English (of them) that
  B1 learners never meet in school. "Fn pointers" (function pointers)
  are a referenced-before-taught term here. The sentence is a list
  with no examples.
- Plain rewrite: "Some types are copied automatically when you
  assign them. These types are called `Copy` types (define once:
  Rust copies the value; both variables stay usable). `Copy` types
  are: integers, floats (`f32`, `f64`), `bool`, `char`, references
  (`&T`), and tuples or arrays made only of these types. `String`
  and `Vec` are not `Copy`; they move instead (see 3.1)."

Entry L3.04 — "partially moves the struct", "untouched `Copy` fields" [CM]

- Location: Unit 3.3, lines 93–94.
- Quote: "moving one field out of a struct partially moves the
  struct — the whole thing becomes unusable (except untouched
  `Copy` fields)."
- Why it blocks: "partially" and "untouched" are abstract/physical
  words for code. A B1 reader pictures touching with hands. The key
  fact — which parts still work — is inside a parenthesis at the end.
- Plain rewrite: "If you move one field out of a struct, the struct
  is partially moved. After `let name = u.name;`, you cannot use
  `u.name` again, and you cannot use the whole struct `u`. You can
  still read fields that were not moved and whose type is `Copy`,
  such as `u.age` (a number)."

Entry L3.05 — "Reach for it after borrowing fails", "counter bump" [PV][CM]

- Location: Unit 3.4, lines 127–128 and 143–144.
- Quote: "**Idea:** `clone()` is an explicit deep copy — heap
  allocation + memcpy. Reach for it after borrowing fails, not
  before." Gotcha: "`clone()` on `Rc` is cheap (counter bump)".
- Why it blocks: "reach for" (choose to use, like reaching for a
  tool) is a phrasal verb. "Bump" (small push) for increasing a
  counter is slang here. "Allocation" and "memcpy" are technical
  nouns with no plain words.
- Plain rewrite: "`clone()` makes a complete new copy of a value,
  including a new area in the heap for the data. Both variables then
  use the value. Use `clone()` only when borrowing does not work,
  not as your first idea. Cloning a `String` costs time and memory
  because Rust copies all the text. Cloning an `Rc` (Lesson 4.20)
  is cheap: Rust only increases a number that counts the owners."

Entry L3.06 — "locals drop", "runs first, then fields" [JARGON][FF]

- Location: Unit 3.5, lines 168–169.
- Quote: "locals drop in **reverse declaration order**; a struct's
  own `Drop::drop` runs **first**, then fields in declaration order."
- Why it blocks: "drop" as a verb for deleting a value is the
  opposite of B1 "drop" (let fall; Spanish "soltar/dejar caer").
  "Local" (a variable inside a function) and "declaration order"
  (the order you wrote the `let` lines) need plain words.
- Plain rewrite: "Drop (define once) = delete a value and free its
  memory. Variables inside a function (locals) are deleted in the
  reverse order of their `let` lines: last created, first deleted.
  For a struct, Rust first runs your `drop` function (if you wrote
  one), then deletes the fields in the order you wrote them in the
  struct."

Entry L3.07 — "looks without owning", "accept the *view*, not the
container", "coexist", "live at once" [CM][JARGON]

- Location: Unit 3.6, lines 207–209, 223–224.
- Quote: "`&T` looks without owning. Many shared borrows may
  coexist; none may mutate." Gotcha: "accept the *view*, not the
  container." Checkpoint answer: "(Unlimited — while no `&mut`
  exists.)"
- Why it blocks: "view" and "container" are metaphors for `&str`
  and `String`. "Coexist" and "live at once" are abstract ways to
  say "exist at the same time". A B1 reader may not connect "view"
  to "read-only window on the text".
- Plain rewrite: "A shared borrow `&T` (define once) lets code read
  a value. The borrower does not become the owner. Many shared
  borrows can exist at the same time, if there is no mutable borrow
  (`&mut`) at that time. Shared borrows cannot change the value.
  For a function that only reads text, ask for `&str`, not `&String`.
  `&str` is a read-only window on text; it works with both a `String`
  and a text literal. Prefer `&str` parameters over `&String`
  parameters."

Entry L3.08 — "coerces", "derefs", "auto-ref/auto-deref" [JARGON]

- Location: Unit 3.7, lines 247–249.
- Quote: "`&String` coerces to `&str` automatically where `&str` is
  expected (`String` derefs to `str`). Same for `&Vec<T>` → `&[T]`,
  `&Box<T>` → `&T`. Method calls auto-ref/auto-deref too."
- Why it blocks: the whole Idea line is jargon with no plain sentence.
  "Coerce" and "deref" are advanced verbs. A B1 learner cannot learn
  the idea from this line; only from the example code.
- Plain rewrite: "Rust can change one reference type to another
  similar type automatically. This automatic change is called
  coercion (define once). Example: `&String` becomes `&str` when a
  function needs `&str`. No copy is made; the text stays in one
  place. The same happens with `&Vec<T>` to `&[T]` and `&Box<T>` to
  `&T`. Rust also finds methods automatically: you can call a method
  of `str` on a `String`, and Rust changes the reference for you."

Entry L3.09 — heading "(Idiom)", "zero benefit (SO canonical thread)" [FF][JARGON]

- Location: Unit 3.8, lines 283–286.
- Quote: "### 3.8 `&str` Parameters (Idiom)" and "`&String`-taking
  fns reject `&str` callers for zero benefit (SO canonical thread)".
- Why it blocks: [FF] English "idiom" means a natural expression or,
  in programming, the usual accepted way to write code. Spanish
  "idioma" means language. A B1 reader reads the heading as
  "…Parameters (Language)" and is lost. "SO" (Stack Overflow),
  "canonical" (the accepted standard answer), and "thread"
  (a discussion page) are all undefined abbreviations/jargon.
- Plain rewrite: "### 3.8 `&str` parameters (the usual Rust style).
  Idiom in this course means: the way experienced Rust programmers
  normally write code. Accept `&str` (or `&[T]`) in functions that
  only read text. A function that requires `&String` cannot accept
  a `&str` literal, and it gives no advantage. The accepted answer
  on Stack Overflow (a question-and-answer website) says the same."

Entry L3.10 — "exactly one writer", "live", "tracks the grant",
"(the whole safety story)" [JARGON]

- Location: Unit 3.9, lines 319–321 and 338.
- Quote: "`&mut T` — exactly **one** writer, no shared borrows while
  live. … Many readers XOR one writer, never both (the whole safety
  story)." Checkpoint answer: "(compiler tracks the grant)".
- Why it blocks: my maths helps with XOR (exclusive or), but "live"
  (existing now), "grant" (permission, a noun from law), and "the
  whole safety story" (the whole reason Rust is safe) are not plain.
  "Writer/reader" for code that changes/reads is undefined metaphor.
- Plain rewrite: "A mutable borrow `&mut T` (define once) lets one
  part of code change a value. While this borrow exists, no other
  borrow of that value can exist: no second `&mut`, and no shared
  `&` for reading. The rule is: many readers (`&`) OR one writer
  (`&mut`), never both at the same time. This one rule is the main
  reason Rust programs are safe without a garbage collector. To
  create `&mut`, the variable itself must be `mut` (`let mut s`),
  so Rust can check that you intended changes."

Entry L3.11 — "NLL", "live shared borrow overlaps mutation", "the
whole buffer" [JARGON]

- Location: Unit 3.10, lines 365–367 and 395–396.
- Quote: "E0502 fires when a **live** shared borrow overlaps
  mutation. NLL: borrows end at last use." Gotcha: "a slice borrows
  the *whole buffer* — `&s[..5]` blocks any `&mut s` while `first`
  lives."
- Why it blocks: "NLL" is an acronym with no expansion (Non-Lexical
  Lifetimes). "Overlap" and "buffer" (the memory area of a `String`)
  are undefined. "Fires" for an error appearing is a metaphor.
- Plain rewrite: "Error E0502 appears when you read a value through
  a shared borrow (`&`) and change the same value (`&mut`) at the
  same time. Rust ends a borrow after its last use (this rule is
  called NLL; you do not need the full name). A slice like
  `&s[..5]` borrows the whole `String`, not only the first five
  characters. While `first` exists, you cannot change `s`. Fixes:
  copy the value you need (for example a length number), end the
  borrow with a small block `{ … }`, or return an owned copy."

Entry L3.12 — "sanctioned way", "disjoint `&mut`s" [JARGON]

- Location: Unit 3.11, lines 420–421 and 436.
- Quote: "`v.iter_mut()` yields `&mut T` per element — the sanctioned
  way to mutate in a loop." Gotcha: "`split_at_mut` splits disjoint
  `&mut`s (E0499 fix)".
- Why it blocks: "sanctioned" (officially allowed) is a formal word
  B1 learners do not know. "Disjoint" is a maths word I know, but in
  code it means "separate parts that do not touch"; the lesson does
  not say this. "Per element" is also formal.
- Plain rewrite: "Use `v.iter_mut()` to change every element in a
  loop. It gives you one mutable borrow (`&mut`) for each element,
  one after another. This is the correct Rust way. `for x in &mut v`
  means the same thing. Do not change the length of `v` (for example
  with `push`) inside this loop; Rust stops you with E0502.
  `split_at_mut` gives you two separate mutable borrows for two
  separate parts of one slice at the same time."

Entry L3.13 — "ties the caller's lifetime", "hot paths borrow,
escaping/storage paths own", "borrows a peek" [CM][JARGON]

- Location: Unit 3.12, lines 455–457 and answer line 492.
- Quote: "returning `&str` (a slice of the input) ties the caller's
  lifetime to yours; returning `String` copies but decouples. Choose
  per API: hot paths borrow, escaping/storage paths own." Answer:
  "`first_word` borrows a peek".
- Why it blocks: "tie" (fasten with rope), "decouple" (disconnect),
  "hot path" (the part of the program that runs most often — a
  temperature metaphor), "escaping" (leaving, for a value that
  leaves the function), and "peek" as a noun all need definitions.
  This is also the first use of "lifetime" as a key noun (see L3.14).
- Plain rewrite: "A function can return a slice `&str` of its input,
  or a new owned `String`. If it returns `&str`, the result is
  connected to the input text: the result cannot live longer than
  the input. If it returns `String`, Rust makes a new copy; the
  result lives on its own. Choose like this: code that runs very
  often should borrow (no copy, faster). Code whose result must live
  after the function (for storage, or to return to a user) should
  own a copy. `first_word` returns a short look at the text (a peek);
  `owned_first` returns its own `String` copy."

Entry L3.14 — "Three rules cover 95%", "flows to", "shortest wins",
"hoisting the owner" [CM][LONG]

- Location: Unit 3.13 lines 499–502, 518; Unit 3.14 lines 543–545 and 559–560.
- Quote: "lifetimes are usually inferred. Three rules cover 95% of
  signatures: (1) one lifetime per input ref; (2) single input
  lifetime flows to all outputs; (3) `&self`/`&mut self` lifetime
  flows to method outputs." And: "`'a` = "all involved live at least
  this long" (the shortest wins)." Do it now: "fix by hoisting the
  owner".
- Why it blocks: "cover" (include), "flow" (move like water),
  "wins" (sports competition), and "hoist" (lift with a crane) are
  metaphors for abstract type rules. "Lifetime" itself is used
  before a plain definition: a B1 reader does not know it means
  "how long a value lives".
- Plain rewrite: "A lifetime (define once) = how long a value lives
  (exists in memory). Rust usually guesses lifetimes for you. This
  guessing is called elision (define once). Three rules cover most
  cases (about 95 of 100): (1) Each input reference gets its own
  lifetime. (2) With one input reference, the output gets the same
  lifetime. (3) For methods, the output gets the lifetime of `&self`.
  When Rust cannot guess, write the lifetime yourself: `<'a>`. `'a`
  is a promise: all named values (inputs and result) live at least
  as long as `'a`. The shortest life decides: if one input dies
  early, `'a` must be short. "Hoisting the owner" means: move the
  `let` line for the owner string to an earlier place, outside the
  small block, so it lives longer."

Entry L3.15 — "'static honesty", "a lie", "forces callers to leak",
"smell, not solution" [CM]

- Location: Unit 3.15, lines 586–587 and 600–601.
- Quote: "`'static` = valid for the whole program run. Honest for
  string literals and `static` items; a lie in most APIs (forces
  callers to leak)." Gotcha: "`Box::leak` manufactures `'static` by
  leaking — smell, not solution."
- Why it blocks: honesty/lie/smell are person metaphors for a type
  promise. "Leak" in B1 English is water coming out of a pipe; here
  it means "never free memory, on purpose". "Manufactures" is a
  factory word.
- Plain rewrite: "`'static` (define once) = the value lives for the
  whole time the program runs. It is true for text literals (`"hi"`)
  and for `static` items, because they are inside the program file.
  For most local values, `'static` is false: the value dies early,
  but the type promises it lives forever. Rust stops this. Do not
  use `Box::leak` to force `'static`: it creates a value and never
  frees its memory (leaks memory, like water leaks from a pipe).
  That is a bad sign, not a solution. Use an owned `String` instead."

Entry L3.16 — "enums carry per-variant data", "indirection",
"infinite size", "breaks the cycle" [JARGON]

- Location: Unit 3.16, lines 620–622 and 642.
- Quote: "enums carry per-variant data; recursive enums need
  indirection (`Box<T>`, previewed in 4.19) or infinite size
  (E0072)." Checkpoint answer: "(heap indirection breaks the cycle)".
- Why it blocks: "carry" (hold data), "variant" (one kind of enum),
  "indirection" (an extra level: a box that points to the data),
  and "cycle" (a circle) are all undefined. The idea is important
  but the words hide it.
- Plain rewrite: "An enum (define once) is a type with a fixed list
  of kinds. The kinds are called variants. Each variant can hold
  data. A recursive enum holds itself inside itself, like a list
  inside a list. Rust must know the size of the type, so the enum
  cannot contain itself directly; that size would be infinite
  (error E0072). Solution: put a `Box<T>` or a `Vec<T>` inside. The
  box or vector stores its data on the heap and holds only a small
  pointer inside the enum. The size is then finite. This extra
  level (value → box → data) is called indirection (define once)."

Entry L3.17 — "the feature, not a tax", "loudly", "silences" [CM]

- Location: Unit 3.17, lines 660–661 and 678.
- Quote: "The compiler *forces* handling — the feature, not a tax.
  Prefer explicit arms over `_`." Gotcha: "`_` silences E0004 and
  *future* variants — new cases pass silently. Explicit arms >
  `_`."
- Why it blocks: "tax" (money paid to the government) as a metaphor
  for "extra annoying work" does not travel to all cultures. "Loudly"
  and "silently" for error messages are sound metaphors.
- Plain rewrite: "The missing-part error E0004 is helpful, not extra
  work. The compiler makes you write a part for every variant.
  Prefer parts with names (`Signal::Slow(_) => …`) over `_`.
  `_` stops the error today, but it also accepts new variants in
  the future with no error and no part. A new variant then does
  nothing, and you do not notice. Named parts give a clear error
  message when a new variant appears."

Entry L3.18 — "combinators", "bridges", "closure skipped" [JARGON]

- Location: Unit 3.18, lines 703–704 and 722.
- Quote: "`map`/`and_then`/`filter`/`unwrap_or` chain without
  `unwrap` panics. `ok()?` bridges `Result`→`Option` in `Option`
  fns." Checkpoint answer: "(*stays `None`, closure skipped*)".
- Why it blocks: "combinator" is a maths/programming term (my maths
  helps, but B1 English does not define it). "Bridge" is a
  construction metaphor for conversion. "Closure" — the `|p| p + 1`
  function — appears in the checkpoint answer before teaching.
- Plain rewrite: "Combinators (define once) = small methods that
  connect operations on `Option` values, one after another, like
  links in a chain. With `map`, `and_then`, `filter`, and
  `unwrap_or` you can work with `Option` without calling `unwrap`
  (which panics on `None`). A closure (define once) = a small
  unnamed function written inline, like `|p| p + 1`. If the value
  is `None`, Rust does not run the closure; the result stays
  `None`. `ok()?` converts a `Result` to an `Option` inside a
  function that returns `Option`: `Ok(x)` becomes `Some(x)`, and
  `Err` becomes an early return of `None`."

Entry L3.19 — "narrows the type", "must diverge" [JARGON]

- Location: Unit 3.19, lines 747 and 764–765.
- Quote: "`let PAT = expr else { diverge; };` narrows the type
  afterwards (stable 1.65). The `else` must diverge (`return`/
  `break`/`panic`)." Checkpoint answer: "(inner T, narrowed)".
- Why it blocks: "narrow" in B1 English means small in width (a
  narrow street). "Diverge" is a formal verb (go in different
  directions). Neither word gives the programming meaning.
- Plain rewrite: "`let … else` (define once) = match a value, and
  run an exit block if it does not match. The `else` block must
  exit the function or loop: `return`, `break`, or `panic`. It
  cannot give a normal value. After the `let … else` line, Rust
  knows the value matched, so the variable has the inner type.
  Example: after `let Some(x) = opt else { return; };`, `x` is the
  inner value, not an `Option`."

Entry L3.20 — "exam in disguise", "borrowing edition", "The diff
*is* the lesson", "zero alloc" [CM][JARGON]

- Location: Unit 3.20, lines 783–785 and 814–817.
- Quote: "**Idea:** the unit exam in disguise — whole-line/char
  counts + longest word, **borrowing edition** (slices, zero alloc)
  vs **owned edition** (`String` returns). The diff *is* the
  lesson." Checkpoint: "borrowed==owned output, borrowing version
  has zero `to_string()` calls."
- Why it blocks: "in disguise" (in a costume, hiding identity),
  "edition" (a version of a book, here: a version of the program),
  "diff" (abbreviation for difference between two texts), and
  "alloc" (abbreviation for allocation) are all compressed slang.
  The gate line at 815 combines five abbreviations.
- Plain rewrite: "This project is the Unit 3 test, in the form of a
  program. It counts words, lines, and characters, and finds the
  longest word. Write it in two versions. Version 1 (borrowing):
  use slices (`&str`), with zero allocations (you make no new heap
  memory; `alloc` is short for allocation). Version 2 (owned):
  return new `String` values. The two versions print the same
  result; the difference between the code is the lesson. Evidence
  for Version 1: mark every `to_string()` in the code — there
  should be none."

### 1.3 Unit 7 — Ecosystem & Professional Practice (7.1–7.16)

Entry L7.01 — "prose names the exact wiring", "pinned reqwest block",
"prepend", "opt-in `heavy`", "SNIP:FRAG" [CM][JARGON]

- Location: Unit 7 introduction, lines 3–14.
- Quote: "Crates here are marked `SNIP:FRAG` (they need `cargo add`)
  — the prose names the exact wiring, like the pinned reqwest block."
  And: "prepend `C:\msys64\mingw64\bin` to `PATH` first — otherwise
  `windows-sys` fails with “error calling dlltool”."
- Why it blocks: "prose" (normal text, not code), "wiring" (electric
  cables in a wall, here: the setup lines), "pinned" (fixed to one
  version), "prepend" (put at the front; B1 learners know "add", not
  "prepend"), and "opt-in" (you choose to include it) all arrive
  before any lesson. The host paragraph also packs five technical
  facts (companions, PATH, dlltool, alloca, C compiler) into one block.
- Plain rewrite: "In this unit, code examples are marked `SNIP:FRAG`.
  FRAG means fragment: the code needs an external crate (see
  glossary G12), so you cannot run it alone. The text around the
  code gives the exact setup lines you need. On this Windows
  computer, first add this folder to `PATH` (put it at the front of
  the list): `C:\msys64\mingw64\bin`. Without this step, a tool
  (`windows-sys`) fails with the message “error calling dlltool”.
  The large test tools `proptest` and Criterion are opt-in (define
  once: you choose to install them; the course does not require
  them). They need a C compiler; see Lessons 7.7 and 7.9."

Entry L7.02 — "fields round-trip automatically", "generated glue",
"wire names ≠ field names" [CM][JARGON]

- Location: Unit 7.1, lines 20–22, 41–42.
- Quote: "Types must derive `Serialize`/`Deserialize`; fields
  round-trip automatically." Gotcha: "`#[serde(rename_all =
  "camelCase")]` — field names ≠ wire names." Checkpoint answer:
  "(derive — generated glue)".
- Why it blocks: "round-trip" is a travel phrase (go and return)
  for "convert to JSON and back to a value". "Glue" is office
  metaphor for connecting code. "Wire" (cables) for "the JSON text
  that travels between programs" is undefined. "Derive" (get
  automatically from an attribute) is also not defined in the line.
- Plain rewrite: "`serde` (define once: a crate that converts values
  to text and back) with `derive` creates the conversion code for
  you. Your struct must have `#[derive(Serialize, Deserialize)]`.
  Serialize (define once) = value → JSON text. Deserialize =
  JSON text → value. The fields convert automatically. Convert a
  value to JSON and back, and you get the same value; this return
  trip is sometimes called a round-trip. Field names in your code
  do not need to equal key names in the JSON. With
  `#[serde(rename_all = "camelCase")]`, your field `host_name`
  becomes `"hostName"` in JSON. The JSON keys are called wire names
  (the names on the network), to distinguish them from field names."

Entry L7.03 — "You hand-wrote this shape", "source() chain reaches",
[FF] "libraries" [CM]

- Location: Unit 7.2, lines 63 and 86–87.
- Quote: "You hand-wrote this shape in 2.21 — these crates generate
  it." Gotcha: "error types in libraries must name `source()`
  chains — `#[from]` does that for you."
- Why it blocks: "hand-wrote" and "shape" are metaphors (code as a
  physical object). "Chain reaches" needs a concrete picture: an
  error message that includes the first, deeper error. [FF]
  "Libraries": Spanish readers know "librería" = bookshop and
  "biblioteca" = library of books. In programming, a library is a
  collection of reusable code (a crate). The lesson uses "libraries
  use `thiserror`" with no warning.
- Plain rewrite: "In Lesson 2.21 you wrote this error code by hand.
  The crates `thiserror` and `anyhow` write it for you automatically.
  A library (define once: reusable code published for other programs;
  not a bookshop) should return its own error types with `thiserror`.
  A finished program (a binary) can use `anyhow` error contexts.
  Every error type should name its source: the deeper error that
  caused it. Example: a file error is the source of your config
  error. With `#[from]`, `thiserror` writes the `source()` method
  for you, and the `?` operator converts the error automatically."

Entry L7.04 — "help/validation free", "drift class", "pin versions" [PV]

- Location: Unit 7.3, lines 133–134.
- Quote: "Gotcha: `derive` feature is required for the attribute
  API — same drift class as reqwest features (pin versions)."
  Checkpoint answer: "(hand: zero deps, manual help; clap:
  help/validation free)".
- Why it blocks: "free" has two B1 meanings (no cost; not busy/
  contained). Here it means "you get it without writing code", which
  is neither. "Drift" (slow movement, like a boat) for "version
  difference problems" and "pin" (fix with a pin) are metaphors.
- Plain rewrite: "You must install `clap` with the `derive` feature:
  `cargo add clap --features derive`. Without it, the attribute
  code (`#[derive(Parser)]`) does not compile. Fix versions to exact
  numbers (pin = write an exact version, so it cannot change
  silently). Compare: code with `env::args` (Lesson 5.20) has no
  external crates, but help text and checks are manual work. With
  `clap`, help text (`--help`) and input checks are created for
  you; you do not write them yourself."

Entry L7.05 — "Library facade vs framework", "Subscriber setup
lives in `main`", "ad-hoc stdout", "event fields" [CM][FF][JARGON]

- Location: Unit 7.4, lines 152–154, 168, 170.
- Quote: "Library facade `log` vs framework `tracing` — pick
  `tracing` for new async code. Subscriber setup lives in `main`."
  Do it now: "`RUST_LOG=debug` filtering (`EnvFilter`) — span fields
  vs event fields."
- Why it blocks: "facade" is the front of a building (Spanish
  "fachada" is a true cognate for the building word, but the
  programming meaning "simple front over complex code" is different).
  "Lives in" (is located in), "ad-hoc" (Latin: for this one case
  only), "span", "subscriber", and "event" are all undefined.
  [FF] Spanish "evento" is a social event (a party, a concert); a
  tracing event is a log record.
- Plain rewrite: "`tracing` makes structured log messages: text
  plus named values, like `info!(n = n, "working")`. The crate
  `log` is a simple front (a facade, define once: a small interface
  over other implementations). `tracing` is a full framework
  (define once: a complete system with fixed parts you plug into).
  For new asynchronous code, choose `tracing`. The subscriber
  (define once: the part that receives log messages and prints or
  saves them) is set up once in `main`. Lesson 7.11 shows the setup.
  Do not use `println!` for library messages. `println!` writes to
  the screen immediately and cannot be filtered; log messages can
  be filtered by level and searched by their named fields. An event
  (define once) = one log record. A span (define once) = a named
  period of work containing several events."

Entry L7.06 — "no catastrophic backtracking", "hostile input",
"non-overlapping by contract", "no look-around" [JARGON][CM]

- Location: Unit 7.5, lines 192–194, 212, 214.
- Quote: "**Idea:** `cargo add regex` — linear-time regex (no
  catastrophic backtracking), Unicode-aware." Do it now: "`find_iter`
  is non-overlapping by contract … overlapping search needs a
  manual advance loop; the `regex` crate deliberately has no
  look-around". Checkpoint answer: "(no exponential backtracking on
  hostile input)".
- Why it blocks: "catastrophic", "backtracking", "exponential",
  "hostile" (an enemy soldier, here: bad input made to cause a
  very slow program), "by contract" (by the rules of the crate),
  and "look-around" are five undefined terms in one lesson. My
  maths helps with "linear" and "exponential", not with the others.
- Plain rewrite: "`regex` finds text patterns (regular
  expressions). `Regex::new(r"…")` builds a pattern;
  `is_match` tests, `find` searches, `captures` reads named parts,
  `replace_all` changes text. This crate works in linear time
  (define once: work grows in proportion to the text length; there
  is no step-by-step retry explosion — backtracking, define once:
  trying a first way, failing, and trying the next way again and
  again). Other regex engines can become extremely slow on hostile
  input (define once: input made to cause slowness). This crate
  cannot. `find_iter` finds matches that do not overlap, by its
  rules (its contract): pattern `aa` in `"aaaa"` matches at positions
  0 and 2, not at 1. The crate has no look-around (you cannot say
  "aa, but not preceded by a"). For overlapping matches, write a
  manual loop that moves the search start by one character."

Entry L7.07 — "work-stealing pool underneath", "crossover size",
"tiny inputs pay pool overhead" [CM][PV]

- Location: Unit 7.6, lines 232–233, 245–247.
- Quote: "`par_iter()` from rayon turns iterators parallel with one
  word change; work-stealing pool underneath." Do it now: "note
  the crossover size." Gotcha: "tiny inputs pay pool overhead;
  `par_chunks` for batching."
- Why it blocks: "stealing" (taking without permission), "pool"
  (swimming water; here: a group of worker threads), "underneath",
  "crossover" (the point where parallel becomes faster), and "pay"
  (money; here: cost time) are metaphors stacked on each other.
- Plain rewrite: "`rayon` runs loop work on several CPU threads at
  the same time (in parallel). Change `iter()` to `par_iter()` —
  one word. Underneath, `rayon` keeps a pool (define once: a group
  of worker threads ready to use). Idle workers take unfinished
  work from busy workers; this sharing is called work-stealing.
  Use `rayon` only for CPU work (calculation), not for waiting
  (input/output). For very small inputs, starting the pool costs
  more time than it saves. The crossover size (define once) = the
  input size where parallel work first becomes faster than normal
  work. Use `par_chunks` to process data in batches."

Entry L7.08 — "shrinks failures to minimal examples", "they never
ship" [CM][PV]

- Location: Unit 7.7, lines 265–266 and 297.
- Quote: "**Idea:** `proptest` generates hundreds of cases (shrinks
  failures to minimal examples)." Gotcha: "put proptest/Criterion-
  class test deps under `[dev-dependencies]` — they never ship."
- Why it blocks: "shrink" (make smaller) for reducing a failing test
  case to its smallest form is understandable only after the idea
  is known. "Ship" (send by boat; here: include in the finished
  program that other people receive) is used in Units 7.7–7.16
  without definition (see L7.16 and Top-10 item 8).
- Plain rewrite: "`proptest` creates hundreds of test values
  automatically and checks your property (define once: a rule that
  must always be true, like "a + b equals b + a"). If a value fails,
  `proptest` makes the failing example smaller and smaller until
  it is minimal (the shrinker). You then see the smallest failing
  case in the error message. Put test-only crates (`proptest`,
  Criterion) under `[dev-dependencies]` in `Cargo.toml`. Dev-only
  means: they are used for tests and are not included in the
  finished program you give to users. Note: `clap` is different —
  in a command-line program it is a normal dependency, because the
  finished program uses it."

Entry L7.09 — "snapshot churn in CI", "never blanket-accept",
"golden-master" [CM]

- Location: Unit 7.8, lines 319–321, 341–343.
- Quote: "**Gotcha:** snapshot churn in CI = review the diff like
  code; never blanket-accept." Checkpoint answer: "(exact output
  shape — golden-master)".
- Why it blocks: "churn" (the movement of a butter machine; here:
  frequent changes), "blanket" (a bed cover; here: accept all
  changes without looking), "diff" (text difference), and
  "golden-master" (a film master copy; here: the saved expected
  output) are all culture-bound metaphors carrying the instruction.
- Plain rewrite: "A snapshot test (define once) saves the exact
  output of your program in a file (the snapshot). The next run
  compares new output with the saved file. `insta` is a crate for
  this. First run: `insta` writes `.snap.new` files and the test
  fails — this is normal. Read the difference between old and new
  output (`cargo insta review`). Only then accept the new snapshot.
  Frequent snapshot changes in CI (automatic test runs) mean: read
  every difference like code review. Never accept all changes
  without looking (blanket-accept). The saved snapshot is the
  golden master: the one correct output you compare against."

Entry L7.10 — "regression-tracked timings", "micro-benches lie",
"end-to-end where it matters", "harness" [CM][JARGON]

- Location: Unit 7.9, lines 366–368, 385, 391.
- Quote: "`Criterion` groups give regression-tracked timings."
  Gotcha: "micro-benches lie — measure end-to-end where it matters;
  release profile on."
- Why it blocks: "regression" in everyday English means going
  backward (after an illness); in software it means "the program
  became slower than before". "Lie", "end-to-end", and "harness"
  (horse equipment; here: the test program that runs benchmarks)
  are undefined.
- Plain rewrite: "A benchmark (define once) measures how fast code
  runs. `Criterion` runs your code many times and saves the times.
  Later runs compare with the saved times; if the code became
  slower, that is a regression (define once: an unwanted change to
  slower or worse behaviour). The bench harness (define once: the
  program that starts and runs the benchmarks) must be disabled in
  `Cargo.toml`: `harness = false`. Small benchmarks can lie
  (mislead): they measure one tiny function, not your real program.
  Measure the whole program from start to finish (end-to-end)
  where speed matters to users. Always measure the release build,
  not the debug build."

Entry L7.11 — "flamegraph a hot loop", "hot spots", "`samply
record`" [CM][FF]

- Location: Unit 7.10, lines 415–418 and 427.
- Quote: "**Do it now:** flamegraph a hot loop you wrote (2.5 fib)
  — find the `fib` frames." Gotcha: "debug builds lie about hot
  spots; profile `--release` only."
- Why it blocks: "flamegraph" (a picture that looks like flames),
  "hot" (fast/slow part of code — temperature metaphor), "frames"
  (the levels in a stack picture), and "spots" (places) all need
  the literal mechanism beside them. [FF] "record": in school
  English "record" is a best result (Spanish "récord"); here the
  verb means "save a measurement".
- Plain rewrite: "Profiling (define once) = measuring where your
  program spends time. A flamegraph is a picture: wide bars show
  functions that use much time; the picture looks like flames.
  The hot loop (define once: the part that runs most often and
  costs most time) is the bar to find. On this Windows computer,
  use `samply` (it saves profiles in Firefox format), not
  `cargo flamegraph` (that tool needs Linux `perf` and administrator
  rights). Commands: `cargo install samply`, `cargo build --release`,
  then `samply record .\target\release\app.exe`. Record (verb) =
  save the measurement. Debug builds are slow and not optimized;
  their hot spots (the slow places) are different from the release
  build. Measure release builds only. Measure first; guess later."

Entry L7.12 — "first user frame", "`dbg!` state dumps", "modulo
path"; [FF] "in one commit" [JARGON]

- Location: Unit 7.11, lines 448–450, 463–464; Unit 7.12 line 499.
- Quote: "Panic messages name the *first* user frame — start there,
  not at the top." Gotcha: "`dbg!` writes stderr (safe in tests
  with `--nocapture`)." And in 7.12 the answer to the 7.11 quick
  check says "stderr line (modulo path)".
- Why it blocks: "frame" (a picture border; here: one level in the
  call stack), "dump" (throw away; here: print internal values),
  and "modulo" (a preposition meaning "except for") are undefined.
  [FF] In 7.12: "Refactor + behaviour change in one commit?" Spanish
  "cometer" means to commit a crime or error. A Git commit is a
  saved change in version history; the lesson never says so here.
- Plain rewrite: "With `RUST_BACKTRACE=1`, a panic message lists
  the call stack (define once: the list of functions that called
  each other). Each line is a frame (define once: one level in
  that list). Find the first frame that is your code, not library
  code, and start debugging there. `dbg!(value)` prints the value
  and its place in the code to stderr (a state dump: a print of
  internal values). It is safe in tests with `--nocapture`.
  Backtraces are off by default. First step after an unexplained
  panic: set `RUST_BACKTRACE=1` and run again. In Lesson 7.12,
  "commit" means one saved change in Git history. Do not mix a
  refactor (same behaviour, cleaner code) with a behaviour change
  in one commit; use separate commits."

Entry L7.13 — "comments rot instantly", "not buried in arithmetic",
"constant lives with its reason"; [FF] "behaviour" spelling [CM]

- Location: Unit 7.12, lines 482–484, 489–491, 498.
- Quote: "extract helpers, name by intent, “comments say *why*”."
  Code comment: "constant lives with its reason, not buried in
  arithmetic." Gotcha: "“why” comments only — `// increment i`
  comments rot instantly."
- Why it blocks: "rot" (food becomes bad), "buried" (in a grave),
  and "lives with" are metaphors for "becomes wrong" and "is written
  near". The spelling "behaviour" (British) appears here while
  other files use US spelling (see Top-10 item 10).
- Plain rewrite: "Refactoring (define once) = changing code to be
  cleaner, with no change in behaviour (what the program does).
  Extract small helper functions. Name variables by their purpose.
  Comments should say why, not what. Write the constant near its
  reason: `const TAX_NUM: i64 = 825;` with the comment "8.25% tax".
  Do not hide the reason inside arithmetic. A comment that repeats
  the code (`// increment i` above `i += 1`) becomes wrong quickly
  when the code changes; it rots (becomes false and misleading).
  The refactor loop: tests pass → make one tiny change → tests
  pass again. Behaviour never changes during a refactor."

Entry L7.14 — "CI-local parity", "Lint gate command",
"deliberately unformatted" [FF][JARGON]

- Location: Unit 7.13, lines 521–523, 543–544.
- Quote: "push with a deliberately unformatted file; watch the fmt
  step fail". Gotcha: "CI-local parity: run the same three commands
  before pushing." Checkpoint: "Lint gate command? *(clippy `-- -D
  warnings`)*".
- Why it blocks: [FF] "deliberately" is often misread by Spanish
  speakers as "slowly" (Spanish "deliberadamente" = on purpose,
  which is correct, but English learners meet the formal word
  rarely; the safe B1 word is "on purpose"). "Parity" (equality)
  is abstract. "Lint" (a warning from a checker program) and
  "gate" (required check) are undefined.
- Plain rewrite: "Do it now: push a file with wrong format on
  purpose. Watch the CI step `cargo fmt --check` fail. Then fix
  the format. CI (define once: continuous integration — an
  automatic computer that runs checks on every push) runs three
  steps: `cargo fmt --check` (format), `cargo clippy --all-targets
  -- -D warnings` (lint, define once: automatic warnings about
  suspicious code; `-D warnings` means warnings are errors), and
  `cargo test`. Run the same three commands on your computer before
  you push; then local and CI results are the same (parity)."

Entry L7.15 — "vet `itertools`", "stale maintainer", "`sane`
downloads", "yanked" [FF][CM]

- Location: Unit 7.14, lines 562–565, 574, 580–582.
- Quote: "**Do it now:** vet `itertools` with all five questions."
  Gotcha: "a famous crate with a stale maintainer is still a risk".
  Idea: "downloads/ reverse-deps sane?" Quick check: "A dependency
  is yanked from crates.io yesterday."
- Why it blocks: [FF] "vet" as a verb (check carefully before use)
  collides with Spanish "veterinario" (animal doctor) and English
  "vet" the noun. "Stale" is bread that is no longer fresh; here:
  a maintainer who stopped updating the crate. "Sane" (mentally
  healthy) here means "reasonable". "Yanked" (pulled suddenly)
  is the crates.io action for removing a version from new downloads.
- Plain rewrite: "Vetting (define once) = checking a crate carefully
  before you use it. Do it now: vet (check) the crate `itertools`
  with all five questions below, and write the answers in your
  project README. (1) Recent release in the last 12 months?
  (2) Downloads and reverse dependencies (other crates that use it)
  reasonable numbers? (3) Licence (MIT or Apache)? (4) `cargo audit`
  clean, with no known security problems? (5) Read the README and
  the module you need. A famous crate is still a risk if its
  maintainer stopped work a long time ago (a stale maintainer).
  Check the project page, not only the download number. Yanked
  (define once) = the publisher marked a version so new projects
  cannot select it."

Entry L7.16 — "Release Hygiene", "semver bumps", "trusted publishing
beats stored tokens"; "ROADMAP track", "ship it to the bar", "warm-ups
beats", "Honest capstone bar" [CM][PV]

- Location: Unit 7.15, lines 593–599, 608–609; Unit 7.16, lines
  627–632 and 636–640.
- Quote: "publish checklist: metadata … → dry-run in CI → MSRV
  matrix → CHANGELOG + semver bumps → yank (never delete) bad
  versions." Gotcha: "trusted publishing beats stored tokens".
  And: "pick ONE ROADMAP track … and ship it to the bar … Three
  finished ★★★★ beats thirty warm-ups". Code comment: "Honest
  capstone bar (printed, not code)".
- Why it blocks: "hygiene" (keeping the body clean) for software
  release steps, "bump" (a small hit) for a version-number increase,
  "beats" (wins a fight/game) for "is better than", "track/bar/
  warm-ups" (sport and pub metaphors), "MSRV", "SPDX", "dry-run",
  and "capstone" are undefined. The bar picture (a horizontal rod
  in high jump) carries the requirement level.
- Plain rewrite: "### 7.15 Publishing cleanly. Before you publish,
  check: package information (`license`, `description`,
  `repository`, `keywords`) is complete; run
  `cargo package --list` to see the files; run a test publication
  (`cargo publish --dry-run`); test on your minimum supported Rust
  version (MSRV, define once: the oldest Rust version you promise
  to support); write the changes in `CHANGELOG`; increase the
  version number correctly (semver, define once: `MAJOR.MINOR.PATCH`;
  a bump is one such increase). Never delete a published version;
  yank a bad version instead (Lesson 7.14). Never save a
  crates.io login token in your code. Trusted publishing (the
  publishing service proves your identity automatically) is better
  than stored tokens (saved passwords). ### 7.16 Choosing your
  specialisation (British spelling in this course). After Unit 7,
  choose ONE path (a track, define once: a planned sequence of
  lessons in one job area: CLI, web, systems, Wasm, or embedded).
  Finish one project to the required level (the bar, define once:
  the minimum quality list). The bar: tests pass, CI is clean,
  documentation builds, a benchmark or demo is in the README,
  error design is reviewed. Three finished projects are better
  than thirty started exercises (warm-ups)."

### 1.4 False-friend and culture-metaphor index

False friends (Spanish speakers; exact in-text quotes):

1. [FF] library — "libraries use `thiserror`" (7.2, L7.03). Spanish
   "librería" is a bookshop. Programming library = reusable code.
2. [FF] idiom — heading "(Idiom)" (3.8, L3.09). Spanish "idioma" =
   language. Programming idiom = usual accepted way to write code.
3. [FF] commit — "in one commit" (7.12 checkpoint, L7.12). Spanish
   "cometer" = commit a crime. Git commit = one saved change.
4. [FF] vet — "vet `itertools`" (7.14, L7.15). Spanish
   "veterinario" = animal doctor. Vet (verb) = check carefully.
5. [FF] record — "`samply record`" (7.10, L7.11). School English
   "record" = best result (Spanish "récord"). Verb = save a measurement.
6. [FF] event — "event fields" (7.4, L7.05). Spanish "evento" =
   social event. Tracing event = one log record.
7. [FF] deliberately — "deliberately unformatted" (7.13, L7.14).
   Safe B1 form: "on purpose". (Spanish "deliberadamente" is a
   true friend in meaning, but the English word is formal and rare.)
8. [FF] facade — "Library facade `log`" (7.4, L7.05). Spanish
   "fachada" = building front. Code facade = simple front interface.

Culture-bound metaphors that do not travel (literal mechanism needed):

1. Muddy boot for newline (1.15, L1.14); river/bucket for input
   (1.13, L1.12); treasure chest / sticky note for `static`/`const`
   (1.6, L1.07); backpack marbles for integer types (1.7, L1.08).
2. Match "tax", error "loudly/silently" (3.17, L3.17); "shortest
   wins", "hoisting" (3.14, L3.14); "'static honesty/lie/smell"
   (3.15, L3.15).
3. Work-stealing pool (7.6, L7.07); golden-master and churn
   (7.8, L7.09); flamegraph / hot spots (7.10, L7.11); comments
   rot / buried (7.12, L7.13); stale bread maintainer (7.14, L7.15).
4. Sport/pub set in 7.16: track, bar, warm-ups, beats (L7.16);
   plus "hygiene" for release steps and "gate" for required checks
   (1.24, L1.19; 7.13, L7.14); "ship" for "include in the finished
   program" (7.7, L7.08).

---

## 2. Checkpoint upgrades

Rotation: MCQ → Predict → Fix → Write-3, repeating without restart
between units (C01 to C60). Each item has one lesson heading from
Units 1, 3, or 7. [B] = basic (recall one fact). [A] = advanced
(transfer the fact to new code). Question stems are kept to 20 words
or fewer where possible; code and options are not counted in the
stem length. All questions are in section 2.1. All answers are
separate, in section 2.2, with one-line explanations.

### 2.1 Questions only

**Unit 1**

C01 (1.1) [MCQ·B] Which tool makes a new Rust project?
A) `rustc hello`  B) `cargo new hello`  C) `rustup new hello`  D) `winget new hello`

C02 (1.2) [Predict·B] What prints?
```rust
fn main() { println!("{} {}", 1, 2); }
```

C03 (1.3) [Fix·B] Fix this code with one word.
```rust
fn main() { let apples = 5; apples = 6; println!("{apples}"); }
```

C04 (1.4) [Write-3·B] Inside `main`, write 3 lines. Start score at 10. Add 5. Print score.

C05 (1.5) [MCQ·B] After `let x = "42"; let x = 42;`, what is `x`?
A) Text, same box  B) Number, new box hides old  C) Number, old erased  D) Error

C06 (1.6) [Predict·B] What prints?
```rust
const MAX_POINTS: u32 = 100_000;
static APP_NAME: &str = "lessons";
fn main() { println!("{APP_NAME} max={MAX_POINTS}"); }
```

C07 (1.7) [Fix·B] Fix by changing the type only. Keep number 300.
```rust
fn main() { let b: u8 = 300; println!("{b}"); }
```

C08 (1.8) [Write-3·B] Write 3 lines in `main`. Print whole `7 / 2` and decimal `7.0 / 2.0` together.

C09 (1.9) [MCQ·B] What is `!true`?
A) `true`  B) `false`  C) `0`  D) Error

C10 (1.10) [Predict·B] What numbers print?
```rust
fn main() { let s = "héllo"; println!("{} {}", s.len(), s.chars().count()); }
```

C11 (1.11) [Fix·A] Fix this code so it builds with three empty texts.
```rust
fn main() { let v = [String::new(); 3]; println!("{}", v.len()); }
```

C12 (1.12) [Write-3·A] In `main`, write 3 lines. Print safe `250 + 10` result, then print `300u16 as u8`.
Given: `fn add_bytes(a: u8, b: u8) -> Option<u8> { a.checked_add(b) }`

C13 (1.13) [MCQ·B] Why must input be `&mut input`?
A) Keyboard sees it  B) `read_line` writes into it  C) `String` always needs `mut`  D) Faster printing

C14 (1.14) [Predict·B] One line `hi` arrives, then input ends. What prints?
```rust
loop { match io::stdin().read_line(&mut buf) {
    Ok(0) => break,
    Ok(_) => println!("got: {}", buf.trim()),
    Err(_) => break,
} }
```

C15 (1.15) [Fix·B] This always gives `Err`. Fix with one word.
```rust
fn main() { match "42\n".parse::<u32>() { Ok(n) => println!("{n}"), Err(_) => println!("bad") } }
```

C16 (1.16) [Write-3·B] `let n = 12;` exists. Write 3 lines: `label` is `"big"` if `n > 10`, else `"small"`. Print `label`. Print `n`.

C17 (1.17) [MCQ·B] `match` on `i32` has no `_` arm. What happens?
A) Compiles, result `()`  B) Error E0004  C) Panic at runtime  D) Matches `1`

C18 (1.18) [Predict·B] What do these calls return, in order?
```rust
fn classify(n: i32) -> &'static str { match n {
    0 => "zero", 1 | 2 | 3 => "low", 4..=9 => "mid",
    n @ 10..=19 => "teens-ish", x if x < 0 => "negative", _ => "other",
} }
fn main() { println!("{} {} {}", classify(2), classify(15), classify(-1)); }
```

C19 (1.19) [Fix·A] Fix into a working let-chain. Use `&&`, no parentheses.
```rust
fn main() { let x = Some(1); let y = Some(2);
  if (let Some(a) = x || let Some(b) = y) { println!("{a} {b}"); } }
```

C20 (1.20) [Write-3·B] Write 3 lines: store loop break value 42 in `found`; print `found 42` line; print `done`.

C21 (1.21) [MCQ·B] Which checks its condition before the first repetition?
A) `loop`  B) `while`  C) Both  D) Neither

C22 (1.22) [Predict·B] What prints?
```rust
fn main() { for i in 0..3 { print!("{i}"); } }
```

C23 (1.23) [Fix·A] Fix with one word so all loops stop.
```rust
fn main() { 'outer: for i in 0..3 { for j in 0..3 {
    if i == 1 && j == 1 { break; } print!("{i}{j} "); } }
  println!("escaped"); }
```

C24 (1.24) [Write-3·A] In the Equal arm (`let mut attempts = 0;` exists), write 3 lines: add one to `attempts`; print `you win`; print `attempts: {attempts}`.

**Unit 3**

C25 (3.1) [MCQ·B] After `let t = s;` (`s` is a `String`), what can you use?
A) Only `s`  B) Only `t`  C) Both  D) Neither

C26 (3.2) [Predict·B] What prints?
```rust
fn main() { let n = 42; let m = n; println!("{n} {m}"); }
```

C27 (3.3) [Fix·A] Fix so both values print. `User { name: String, age: u32 }` exists.
```rust
fn main() { let u = User { name: "Ada".into(), age: 36 };
    let name = u.name; println!("{name} {}", u.name); }
```

C28 (3.4) [Write-3·B] `let s = String::from("hello");` exists. Write 3 lines: clone `s` to `c`; print `s` and `c`; print length of `c`.

C29 (3.5) [MCQ·B] `Guard("A")` is declared first, then `Guard("B")`. Drop order?
A) A, then B  B) B, then A  C) Same time  D) No drop

C30 (3.6) [Predict·B] What prints, line by line?
```rust
fn word_count(text: &str) -> usize { text.split_whitespace().count() }
fn main() { let msg = String::from("hi there");
    println!("{}", word_count(&msg)); println!("{}", word_count(&msg)); println!("{msg}"); }
```

C31 (3.7) [Fix·A] Fix the parameter type. One type word changes.
```rust
fn show(s: &String) { println!("{s}"); }
fn main() { let owned = String::from("hello"); show(&owned); }
```

C32 (3.8) [Write-3·B] `shout(&str)` and `owned = String::from("hi")` exist. Write 3 lines: print `shout(&owned)`; print `shout("lit")`; print `owned`.

C33 (3.9) [MCQ·B] While `&mut s` is live, what else is allowed on `s`?
A) Shared `&s`  B) Second `&mut s`  C) Nothing  D) Print `s` directly

C34 (3.10) [Predict·A] Does it compile? If no, give the error code.
```rust
fn main() { let mut s = String::from("hello world");
    let first = &s[..5]; s.clear(); println!("{first}"); }
```

C35 (3.11) [Fix·A] Fix the iterator so each item can change.
```rust
fn main() { let mut v = vec![String::from("a")];
    for item in v.iter() { item.push_str("!"); } println!("{:?}", v); }
```

C36 (3.12) [Write-3·B] `owned_first` exists; `text` is a `String`. Write 3 lines: store `owned_first(&text)` in `w`; print `w`; print `text`.

C37 (3.13) [MCQ·A] `fn g(x: &str, y: &str) -> &str` has no lifetimes. Why does it fail?
A) Output cannot borrow  B) Rust cannot know which input output uses  C) `&str` forbidden  D) Needs `mut`

C38 (3.14) [Predict·A] What prints?
```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y } }
fn main() { println!("{}", longest("longer string", "short")); }
```

C39 (3.15) [Fix·B] Fix the function so a local `String` works.
```rust
fn needs_static(s: &'static str) { println!("{s}"); }
fn main() { let s = String::from("hi"); needs_static(&s); }
```

C40 (3.16) [Write-3·A] `Tree` and `sum` exist (Lesson 3.16). Write 3 lines in `main`: make `t = Tree::Leaf(5)`; store `sum(&t)` in `s`; print `s`.

C41 (3.17) [MCQ·B] `match` on `Signal` misses `Slow` arm, no `_`. What happens?
A) Error E0004  B) Compiles  C) Panic  D) Result `()`

C42 (3.18) [Predict·B] `parse_port("99999")` is `None`. What prints?
```rust
fn main() { let v = parse_port("99999").map(|p| p + 1); println!("{:?}", v.unwrap_or(0)); }
```

C43 (3.19) [Fix·B] Fix the `else` block. It must exit the function.
```rust
fn f(opt: Option<i32>) -> i32 { let Some(x) = opt else { 0 }; x }
```

C44 (3.20) [Write-3·B] `stats` exists; `text` is the Lesson 3.20 text. Write 3 lines: split `stats(text)` into `w, l, c`; print `words={w} lines={l} chars={c}`; print `{l} lines`.

**Unit 7**

C45 (7.1) [MCQ·B] JSON misses `port: u16`, adds `"extra": 1`. Default result?
A) Error both  B) Error for `port`; `extra` ignored  C) `port = 0`; error on `extra`  D) Both pass, `port = 0`

C46 (7.2) [Predict·B] File does not exist. What does `load_text` return?
Given: `fn load_text(path: &str) -> Result<String, AppError>` with `Io(#[from] std::io::Error)`.

C47 (7.3) [Fix·B] `#[derive(Parser)]` fails. Fix the install command.
```powershell
cargo add clap
```

C48 (7.4) [Write-3·B] Write 3 lines in `main` so `RUST_LOG=debug` filters `tracing` output.

C49 (7.5) [MCQ·B] Pattern `aa` on `"aaaa"` with `find_iter`. Matches at?
A) 0, 1, 2  B) 0 and 2  C) Only 0  D) Panic

C50 (7.6) [Predict·A] What prints?
```rust
use rayon::prelude::*;
fn parallel_square_sum_upto(n: u64) -> u64 { (0..n).into_par_iter().map(|i| i * i).sum() }
fn main() { println!("{}", parallel_square_sum_upto(8)); }
```

C51 (7.7) [Fix·A] Property `a + b` fails with overflow. Give the minimal fix.
Given: `fn add_commutes(a: u64, b: u64)` asserts `prop_assert_eq!(a + b, b + a)`.

C52 (7.8) [Write-3·B] Write a 3-line `insta` snapshot test for `vec!["a", "bb"]`.

C53 (7.9) [MCQ·B] Which lines make Criterion work on stable Rust?
A) `harness = true`  B) Criterion in dev-dependencies + `harness = false`  C) Criterion in normal dependencies only  D) No config needed

C54 (7.10) [Predict·A] You profile a debug build with `samply` to find slow code. Name one problem.

C55 (7.11) [Fix·B] Panic shows no backtrace. Write the one PowerShell line to fix it before `cargo run`.

C56 (7.12) [Write-3·A] Rewrite `total_with_tax` in 3 lines. No overflow for any `i64` price. Price 10000 gives 10825.

C57 (7.13) [MCQ·B] Which CI step catches a broken doc-test?
A) `cargo fmt --check`  B) `cargo clippy -- -D warnings`  C) `cargo test`  D) Cache step

C58 (7.14) [Predict·A] Crate version was yanked yesterday. Predict: (a) fresh build, no lockfile; (b) build with old lockfile pin.

C59 (7.15) [Fix·B] Publish fails: missing fields. `[package]` has only `name`, `version`, `edition`. List the fix lines.

C60 (7.16) [Write-3·B] Write 3 lines for your capstone README: track; first thing to learn; proof (demo or bench).

### 2.2 Answer key (separate; one-line explanations)

C01 — B. `cargo new` makes a project; `rustc` compiles one file, `rustup` manages toolchains.
C02 — `1 2`. Each `{}` hole fills in order with 1, then 2.
C03 — Change line 1 to `let mut apples = 5;`. One word `mut` allows the change; output is 6.
C04 — `let mut score = 10;` / `score += 5;` / `println!("{score}");` prints 15; the box must be `mut` to change.
C05 — B. The second `let` makes a new number variable that hides the old text variable.
C06 — `lessons max=100000`. Underscores in `100_000` are reading aids only and do not print.
C07 — `let b: u16 = 300;`. 300 does not fit in `u8` (0 to 255), so widen the type.
C08 — `let a = 7 / 2;` / `let b = 7.0 / 2.0;` / `println!("{a} {b}");` prints `3 3.5`; whole-number division cuts the fraction.
C09 — B. `!` flips `true` to `false` (and `false` to `true`).
C10 — `6 5`. `é` is one character but two UTF-8 bytes, so bytes = 6 and chars = 5.
C11 — `let v = [const { String::new() }; 3];`. Repeat syntax needs `Copy` elements; `String` is not `Copy`, so build each with a `const` block.
C12 — `let answer = add_bytes(250, 10);` / `println!("{:?}", answer);` / `println!("{}", 300u16 as u8);` prints `None` then `44`; checked addition reports overflow safely, `as` cuts 300 to 44.
C13 — B. `read_line` writes into the `String`, so it needs a mutable borrow `&mut`.
C14 — `got: hi`. One line is read and printed; then `Ok(0)` (end of input) breaks the loop with no spin.
C15 — `"42\n".trim().parse::<u32>()`. Trim removes the trailing newline, which is not a digit and would make parse fail.
C16 — `let label = if n > 10 { "big" } else { "small" };` / `println!("{label}");` / `println!("{n}");` prints `big` then `12`; `if` gives a value and both arms are text.
C17 — B. `match` on `i32` must cover every value; without `_` Rust stops with E0004.
C18 — `low teens-ish negative`. 2 matches the or-pattern, 15 matches `10..=19`, -1 matches the guard `x < 0`.
C19 — `if let Some(a) = x && let Some(b) = y { println!("{a} {b}"); }`. Let-chains join with top-level `&&` only, no parentheses and no `||`.
C20 — `let found = loop { break 42; };` / `println!("found {found}");` / `println!("done");` prints `found 42` then `done`; only `loop` returns a break value.
C21 — B. `while` tests before each repetition including the first; `loop` never tests.
C22 — `012`. The range `0..3` excludes the end value 3, and `print!` adds no spaces or newline.
C23 — Change `break;` to `break 'outer;`. Plain `break` stops only the inner loop; the label stops both loops.
C24 — `attempts += 1;` / `println!("you win");` / `println!("attempts: {attempts}");`. Inside the Equal arm this counts the win and prints it.
C25 — B. `let t = s;` moves the `String`; after the move only the new owner `t` is usable.
C26 — `42 42`. Integers are `Copy` types, so both names stay usable after assignment.
C27 — `let name = &u.name; println!("{name} {}", u.age);` prints `Ada 36`. Borrow the field instead of moving it, so `u` stays usable.
C28 — `let c = s.clone();` / `println!("{s} {c}");` / `println!("{}", c.len());` prints `hello hello` then `5`; clone makes a second owned copy.
C29 — B. Locals drop in reverse declaration order: B (declared last) drops before A.
C30 — `2`, `2`, `hi there`. Borrowing with `&msg` does not move it, so the count and the text work every time.
C31 — `fn show(s: &str)`. `&String` coerces to `&str` automatically, and `&str` parameters also accept literals.
C32 — `println!("{}", shout(&owned));` / `println!("{}", shout("lit"));` / `println!("{owned}");` prints `HI!`, `LIT!`, `hi`; borrowed calls never move `owned`.
C33 — C. While a `&mut` borrow is live, no other borrow of the same value can exist.
C34 — No; E0502. The slice borrow `first` is still live (printed later) while `s.clear()` tries to mutate.
C35 — `for item in v.iter_mut() { item.push_str("!"); }`. `iter()` gives shared borrows that cannot change; `iter_mut()` gives one `&mut` per element.
C36 — `let w = owned_first(&text);` / `println!("{w}");` / `println!("{text}");`. The owned copy is independent, so `text` is still usable afterwards.
C37 — B. With two input lifetimes and no annotation, elision cannot choose which input the output borrows from.
C38 — `longer string`. The longer input wins the `if`, and the result borrows from it under lifetime `'a`.
C39 — `fn needs_static(s: &str) { println!("{s}"); }`. A local `String` slice is not `'static`; remove the false promise.
C40 — `let t = Tree::Leaf(5);` / `let s = sum(&t);` / `println!("{s}");` prints `5`; `sum` reads the leaf value through a borrow.
C41 — A. `match` must cover every variant; a missing arm without `_` is error E0004.
C42 — `0`. `None` stays `None` through `map` (the closure never runs), so `unwrap_or(0)` gives 0.
C43 — `let Some(x) = opt else { return 0; }; x`. The `else` block must diverge (exit), so return a value from the function.
C44 — `let (w, l, c) = stats(text);` / `println!("words={w} lines={l} chars={c}");` / `println!("{l} lines");`. Destructuring splits the tuple; for the lesson text this prints `words=6 lines=2 chars=30` then `2 lines`.
C45 — B. A missing non-Option field is a deserialize error by default, and unknown fields are ignored unless denied.
C46 — `Err(AppError::Io(...))`. The `#[from]` attribute converts the `std::io::Error` into the typed `AppError::Io` variant for `?`.
C47 — `cargo add clap --features derive`. The `Parser` derive API needs the `derive` feature installed.
C48 — `tracing_subscriber::fmt()` / `.with_env_filter(tracing_subscriber::EnvFilter::from_default_env())` / `.init();`. The environment variable filters nothing until a subscriber reads it in `main`.
C49 — B. `find_iter` is non-overlapping by contract, so `aa` in `aaaa` matches at 0 and 2 only.
C50 — `140`. The squares 0+1+4+9+16+25+36+49 sum to 140; parallel order does not change integer addition here.
C51 — `prop_assert_eq!(a.wrapping_add(b), b.wrapping_add(a))`. Plain `+` panics on overflow in debug; the shrinker shows a pair like 1 and `u64::MAX`.
C52 — `#[test]` / `fn snap() {` / `insta::assert_debug_snapshot!(vec!["a", "bb"]); }`. The first run writes `.snap.new` and fails until you review and accept it.
C53 — B. Criterion must be a dev-dependency with `harness = false`, because the default libtest harness is nightly-only for benches.
C54 — Debug builds are unoptimized, so their timings and hot spots differ from release builds and mislead slow-code decisions. (Lesson rule: profile `--release` only.)
C55 — `$env:RUST_BACKTRACE=1` (then `cargo run`). Backtraces are off by default; this PowerShell line turns them on for the run.
C56 — `fn total_with_tax(price_cents: i64) -> i64 {` / `(price_cents as i128 + (price_cents as i128 * 825) / 10_000) as i64` / `}`. The `i128` intermediate prevents overflow and 10000 still gives 10825.
C57 — C. `cargo test` runs doc-tests; `fmt --check` only checks format and clippy does not lint doc-tests here.
C58 — (a) The yanked version is not selected for a new resolution (other versions still work). (b) An existing lockfile pin still builds and downloads; yanking affects new resolutions only.
C59 — Add `license = "MIT"` (or SPDX licence) and `description = "..."` under `[package]` (`repository = "..."` is also expected). Crates.io requires licence and description for publishing.
C60 — Example: `Track: CLI` / `First learn: exit codes and error messages` / `Proof: demo run printed below`. One finished track with proof beats several unfinished starts.

---

## 3. Glossary gaps

Top 20 terms used before a plain definition, in order of first damage
to a B1 reader. Each definition is one line and can be copied into
the unit introduction where the term first appears.

1. **gotcha** (Unit 1.1, every lesson) — a hidden problem or trap to
   watch for; read the Gotcha line before you start coding.
2. **peeking** (Unit 1.1, every Quick check) — looking quickly at the
   answer before you try yourself; "try before peeking" means answer
   first, then look.
3. **binary** (Unit 1.1) — the finished program file the computer
   runs; `rustc` turns your source code into a binary.
4. **toolchain** (Unit 1.1) — the set of Rust tools (compiler, cargo,
   formatter) at one version, managed by `rustup`.
5. **dependency (deps)** (Unit 1.1) — an external crate your project
   uses; `cargo add` installs it and lists it in `Cargo.toml`.
6. **stderr** (Unit 1.1) — the second output channel of a program,
   used for error messages; normal output is stdout.
7. **binding** (Unit 1.3) — a name connected to a value by `let`,
   for example `x` in `let x = 5;`.
8. **immutable / mutable (`mut`)** (Units 1.3–1.4) — immutable values
   cannot change after `let`; mutable values (`let mut`) can be
   assigned new values of the same type.
9. **truncate** (Unit 1.7) — to cut a number to a smaller type and
   lose the extra size, as in `300u16 as u8` giving 44.
10. **panic** (Unit 1.12) — a runtime stop: the program ends and
    prints an error message because a safety check failed.
11. **stdin / EOF** (Units 1.13–1.14) — stdin is keyboard/input text
    coming into the program; EOF (end of file) means no more input
    exists, shown by `Ok(0)` from `read_line`.
12. **crate** (Unit 1.24, then all of Unit 7) — a package of Rust
    code (a library or a program) published for reuse, installed
    with `cargo add`.
13. **owner / ownership** (Unit 3.1) — the one variable that controls
    a heap value and deletes it at the end of its life; ownership
    can move to another variable.
14. **heap** (Unit 3.1) — the memory area for growable values such as
    `String` and `Vec`, whose owner frees the memory when dropped.
15. **borrow (`&`, `&mut`)** (Units 3.1, 3.6, 3.9) — temporary access
    to a value without ownership: `&` reads, `&mut` reads and changes,
    with only one kind allowed at a time.
16. **lifetime / elision** (Units 3.12–3.14) — a lifetime is how long
    a value lives; elision is Rust guessing lifetimes from the three
    rules in Lesson 3.13 instead of your writing `<'a>`.
17. **closure** (Unit 3.18 checkpoint; code from Unit 2) — a small
    unnamed function written inline, such as `|p| p + 1` in `.map(...)`.
18. **serialize / deserialize (JSON)** (Unit 7.1) — serialize turns a
    value into JSON text; deserialize turns JSON text back into a
    value; JSON is the standard text format for data exchange.
19. **CLI** (Unit 7.3) — command-line interface: a program you control
    by typing options such as `--help` and `--verbose` in a terminal.
20. **snapshot test** (Unit 7.8) — a test that saves exact program
    output in a file and fails if later output differs, until you
    review and accept the new saved output.

Terms defined inside section 1 rewrites but outside this top-20 list
include: literal, suffix, epsilon, destructure, exhaustive, guard,
slice, coercion, variant, indirection, combinator, diverge, span,
subscriber, benchmark, harness, lint, vetting, yank, MSRV, semver.

---

## 4. Top-10 fix list (ranked by "blocks comprehension" severity)

1. Define "Gotcha" and replace "(try it before peeking)" in every
   lesson with "Hidden problem — read first" and "Try first; do not
   look at the answer yet"; both words repeat 60 times in Units 1, 3, 7.
2. Split every compressed definition sentence (1.12 overflow, Unit 3
   introduction, 7.7 and 7.9 host notes) into short sentences of at
   most about 12 words, one new term per sentence, defined in place.
3. Add a four-line plain-English box at the start of Unit 3 defining
   owner, move, borrow (`&`/`&mut`), and lifetime before the words
   outlive, live, ties, and flows carry the whole explanation.
4. Expand every Unit 7 acronym and code at first use — CLI, JSON,
   SNIP:OK/FRAG/ERR, MSRV, SPDX, CI — with its full name and one-line
   job, because Unit 7 titles assume them before any lesson teaches them.
5. Add false-friend notes for library, idiom, commit, vet, record,
   and event at their first in-unit uses (7.2, 3.8, 7.12, 7.14, 7.10,
   7.4), giving the Spanish meaning and the programming meaning side by side.
6. Keep each culture metaphor only with its literal mechanism in the
   same paragraph — muddy boot (newline), work-stealing pool (idle
   threads take work), golden-master (saved expected output), stale
   maintainer (stopped updating) — or learners remember the picture only.
7. Break long nested paragraphs into numbered steps: Unit 1.13
   river/bucket, Unit 1.15 parse paragraph, Unit 3 gate line (3.20),
   and Unit 7 introduction host paragraph all exceed B1 sentence limits.
8. Replace core-action idioms with literal verbs throughout: spin →
   repeat forever, fall through → go to next part, reach for → use,
   lives in/ties to/flows to → is in / is connected to, ship →
   include in finished program, gate → required check.
9. Explain codes and references once per file in plain words —
   SNIP:OK/FRAG/ERR, E0502/E0004 classes, Phase and §SYNTAX pointers,
   "thereof", "the whole safety story" — or learners skip them as noise.
10. Choose one spelling set per file (US: behavior, license,
    specialize, recognize; or British: behaviour, licence,
    specialisation, recognise) and define personification words for
    types — hostile input, honest/lie for `'static`, benchmarks lie —
    with their literal software meanings at first use.
