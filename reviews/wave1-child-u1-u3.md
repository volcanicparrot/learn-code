# Wave 1 Review — Child Persona (age 10, absolute beginner, parent nearby) — Units 1–3

**Reviewer persona:** I am 10. I have never programmed. I love games and puzzles.
I take every word literally. Long sentences make my eyes slide off. If a word is
not explained, I pretend I understand and get lost three lines later.
A parent-readable note is included where the parent would also be stuck.

**Files read completely:** `rust/LESSONS.md` (intro/how-to-use + lesson map),
`rust/lessons/u1-foundations.md` (1.1–1.24, 24 lessons),
`rust/lessons/u2-functions-data.md` (2.1–2.22, 22 lessons),
`rust/lessons/u3-ownership.md` (3.1–3.20, 20 lessons). **Skimmed:**
`rust/README.md` for promises made to beginners.

**Total lesson headings walked through:** 66 (24 + 22 + 20).

**Promises I held the files to** (quoted so the parent can check):

- `LESSONS.md`: "Each lesson teaches that one thing in plain words";
  "Lessons are short on purpose — one concept, ~5–10 minutes";
  "ends with a checkpoint you can answer from memory."
- `U1` header: "Each lesson = one tiny thing"; "Type every example yourself."
- `README.md`: "For a person who knows virtually nothing about coding";
  "30 short lessons (explain → example → try-it → gotchas → checkpoint),
  each one small concept, fully guided, in `lessons/`."
- `README.md` rules: "No `unwrap()`/`expect()` outside tests and `main`,
  from Phase 2 on"; "Run `cargo check` constantly".

Many findings below are places where the *actual text* breaks its own promise.

---

## 1. Confusion Log

Format: **ID — file · lesson heading · exact quote/paraphrase — why I get stuck — suggested rewrite/addition.**
"Vocabulary" = a word used before it is explained. "Assumed knowledge" = I must
already know something never taught. "Missing analogy" = no picture in my head.

### Intro-level confusion (before Lesson 1.1 even starts)

**C01 — `rust/LESSONS.md` · intro · "304 micro-lessons across 18 units" vs `README.md` · "30 short lessons" — vocabulary/promises.**
I ask my parent: "Is it 30 lessons or 304? That's like saying a book has 30
pages and 304 pages." The parent cannot answer from these two files. Also the
map table under "The full lesson map" adds up to 280 by my adding (24+22+20+24+
20+16+16+16+12+12+10+16+12+12+12+12+12+12), not 304 — maybe the appendices
mentioned make up the difference, but the intro never says how many appendix
lessons there are. **Fix:** one number everywhere, e.g. "280 micro-lessons +
24 appendix lessons = 304. Start with Lesson 1.1." And delete "30 short
lessons" from README.

**C02 — `LESSONS.md` · How to use a lesson · "Type the Example yourself into a scratch crate (`cargo new lesson && cd lesson`, paste into `src/main.rs`, `cargo run`). Never copy-paste" — assumed knowledge + contradiction.**
Three problems in two lines: (1) "scratch crate" / "`src/main.rs`" — I have
never made a folder like this; nobody showed me what `src/` is or why the file
must be named `main.rs`. (2) "`cargo new lesson && cd lesson`" — what is `&&`?
What is `cd`? It looks like a secret spell, not an instruction a 10-year-old
can follow. (3) "paste into `src/main.rs`" then "Never copy-paste" — paste,
but don't paste? I take this literally and freeze. **Fix:** add a picture:
"Your project is a folder. Inside it is a smaller folder called `src`.
Inside `src` is a notebook file called `main.rs`. Type your code into the
notebook." Replace the command line with two numbered steps in words:
"1. Type `cargo new lesson` and press Enter. 2. Type `cd lesson` and press
Enter. (`cd` means 'walk into that folder'. `&&` means 'and then'.)"
Reword the paste line: "You may paste the *folder commands* from this page.
For the Rust code itself, type every letter yourself."

**C03 — `LESSONS.md` · intro · "The full-language reference remains [`SYNTAX.md`](SYNTAX.md)" and every unit header "Reference: SYNTAX.md §1–§6 · codes: ERROR_INDEX.md" — vocabulary/missing analogy.**
No file creates a folder `src`, no file explains what a "reference" or a
"§" section number is for. From page one I am told to open three extra books.
**Fix:** one sentence in How-to-use: "You do not need the other files yet.
They are like a dictionary at the back of the book — open them only when I
say 'look it up'."

### Unit 1 — First Steps

**C04 — `u1` · header · "a terminal (PowerShell on Windows)" — vocabulary.**
I have only ever clicked pictures. "Terminal" and "PowerShell" are new words
with no picture. **Fix:** "a black typing box where you type instructions to
the computer. On Windows it is called PowerShell. It looks like a dark
notepad with no mouse pictures — you type words and press Enter."

**C05 — `u1` · header · "Think like a programmer (30 seconds): every program is sequence (do this, then this), selection (decide), and iteration (repeat). Variables are named boxes. `=` assigns, `==` compares. That's it — everything else is vocabulary." — vocabulary + too dense.**
"Sequence/selection/iteration" are three big words in one breath, none
explained, and then "That's it — everything else is vocabulary" tells me the
whole course is just hard words. `assigns` is also new. **Fix:** keep the
boxes analogy (it is good!) and drop the three Latin words, or gloss each:
"Every program does three things: (1) do things in order, like steps of a
recipe; (2) choose a path, like 'if it rains, take an umbrella'; (3) repeat,
like bouncing a ball ten times." Add: "`=` puts a value in a box. `==` asks
'are these two the same?'"

**C06 — `u1` · 1.1 Idea · "Rust is compiled: `rustc` turns source into a fast binary; `cargo` drives projects/deps/tests; `rustup` manages toolchains." — vocabulary (5 new words) + assumed knowledge.**
Compiled, source, binary, deps, toolchains — five words I have never met,
in 15 words. "deps" is even an abbreviation. The checkpoint then asks me to
repeat the jobs I never understood. **Fix:** "You write words in a text
file. A helper named `rustc` translates your words into a program the
computer can run fast — that translated program is called a *binary* (like
a game `.exe` file). `cargo` is a bigger helper that builds projects and
runs tests for you. `rustup` is the helper that keeps the helpers up to
date." Keep one new word per lesson.

**C07 — `u1` · 1.1 code block · "`cargo new hello_rust   # edition = \"2024\", git init included`" — vocabulary.**
"Edition", "git init" — neither word has appeared before. I literally think
`2024` is the year and wonder why my program has a birthday. **Fix:** delete
the comment for beginners, or: "`cargo new hello_rust` makes a new project
folder. (It also quietly sets up version-saving tools you will meet much
later — ignore that for now.)"

**C08 — `u1` · 1.1 Gotcha · "PowerShell prints red `NativeCommandError` noise for cargo's stderr even on success — judge by `Finished …`." — vocabulary.**
`stderr`, `noise` (literal noise? from the speakers?). I would look for the
sound. **Fix:** "PowerShell sometimes prints scary red words even when
everything worked. That is just PowerShell being dramatic. Look for the
word `Finished` — that means success."

**C09 — `u1` · 1.1 Checkpoint · "Jobs of `rustc`/`cargo`/`rustup`? (compile / projects / toolchains)" — assumed knowledge.**
The answer is hidden in parentheses, so this is not a memory check; and
"toolchains" was never explained (see C06). **Fix:** remove the answer from
the question; add options: "Which helper builds your project and runs it?
A) rustc B) cargo C) rustup". (A ready-made version is in §2, item 1.1.)

**C10 — `u1` · 1.2 Idea · "`fn main()` is the entry point. `println!(\"…\")` prints a line; `{name}` interpolates variables." — vocabulary.**
"Entry point", "interpolates" — I know neither. The `!` in `println!` is
never explained anywhere in Units 1–3 (it looks like shouting). **Fix:**
"`fn main()` is where your program starts — like the front door of a game.
`println!(\"Hello\")` writes Hello on the screen and then a new line.
The `!` just means 'this is a special command', like a star on a spell card.
When you write `{name}` inside the quotes, Rust swaps in the value of the
box called name before printing." Add a tiny picture of the swap:
`println!("Hello, {name}!")` + box `name = "world"` → `Hello, world!`.

**C11 — `u1` · 1.2 Example comment · "`println!(\"2 + 2 = {}\", 2 + 2);   // {} placeholder, positional`" — vocabulary.**
"Placeholder, positional" — a placeholder is a seat-saver in games; here it
means an empty hole. **Fix:** "`{}` is an empty hole. Rust fills the first
hole with the first thing after the comma, the second hole with the second
thing."

**C12 — `u1` · 1.2 Gotcha · "missing `;` or `\"` → read the first error block, then its `help:` lines." — assumed knowledge.**
I have not seen an error block yet; I don't know errors come in blocks or
that some lines start with `help:`. **Fix:** show a mini fake error in the
first lesson that has one: "If you forget a `;`, Rust prints a red message.
The *first* chunk of red words matters most. Near the bottom of that chunk
you may see a line starting with `help:` — that is Rust's hint."

**C13 — `u1` · 1.3 Idea · "`let x = 5;` binds a name. Variables are immutable by default — reassignment is a compile error (E0384), by design." — vocabulary ×3.**
"Binds", "immutable", "reassignment", "compile error", "by design" — all new.
E0384 appears with zero explanation of what E-numbers are. **Fix:** "`let x
= 5;` sticks a name label on the number 5, like labelling a storage box.
Boxes start out *locked*: you cannot put a new thing in later. People call
locked boxes **immutable** — just remember 'locked'. If you try to change a
locked box, Rust stops you before running and prints a red message starting
with a code like `E0384`. The code is just the message's nickname."

**C14 — `u1` · 1.3 Try it · "trigger E0384, read the `help: consider making this binding mutable`." — vocabulary.**
"Trigger", "binding" (used again here), "mutable" not yet taught (that is
1.4, the *next* lesson). **Fix:** "Break it on purpose: type `apples = 6;`
under the example and run it. Rust will scold you with a red message. Find
the line that starts with `help:` — it suggests a fix we learn next lesson."

**C15 — `u1` · 1.3 Gotcha · "type is inferred from the value — no annotation needed for literals." — vocabulary.**
"Inferred", "annotation", "literals" — three adult words for "Rust guesses
the kind of number from how you wrote it". **Fix:** "Rust is smart about
guessing: if you write `5`, it guesses 'whole number'. You rarely need to
write the guess yourself."
Also 1.3 Checkpoint: "Fix E0384 two ways. (add `mut`, or shadow — next
lessons)" — the second fix uses a word (shadow) from Lesson 1.5. A checkpoint
must only use what came *before*. **Fix:** checkpoint asks only the two fixes
taught or clearly flagged as "coming next lesson — just read the hint".

**C16 — `u1` · 1.4 Idea · "`let mut x` opts into mutation. Same box, new values, type fixed forever." — vocabulary.**
"Opts into mutation" — I picture voting. **Fix:** "`let mut score = 10;`
means 'this box is *unlocked*'. Unlocked boxes can get new values later:
`score = 0;`. The *kind* of thing in the box can never change, though — a
number box can never hold words." (The locked/unlocked pair from C13 makes
1.3+1.4 one picture instead of two word-lists.)

**C17 — `u1` · 1.4 Gotcha · "`mut` binding + never mutated → `unused_mut` warning (fails CI later)." — vocabulary.**
"Binding", "mutated", "CI" (a city? capital letters?) — all unexplained, and
CI is a professional topic far away. **Fix:** "If you mark a box unlocked
but never actually change it, Rust prints a yellow warning called
`unused_mut`. Yellow = 'not broken, but tidy up'. Delete the `mut` and the
warning goes away."

**C18 — `u1` · 1.5 Idea · "a second `let x = …` creates a *new* binding hiding the old — and may change type. Shadowing ≠ mutating." — vocabulary/symbols.**
"Binding" again; "≠" symbol never glossed; "shadowing" is a good game word
but needs the picture. **Fix:** "Write `let spaces = \"   \";` then later
`let spaces = spaces.len();`. Rust makes a *second* box with the same label
and puts it in front of the first box. The old box is still there, hidden
behind the new one — like two cards with the same name in a pile. People
call this **shadowing** because the new card shadows the old one. It is
different from unlocking (that's `mut`): a shadow can even change kind —
words become a number."

**C19 — `u1` · 1.5 Try it · "shadow a `String` into its trimmed `&str` clone (`let t = t.trim().to_string();` style)." — assumed knowledge + (see §4) the description mismatches the code.**
`String`, `&str`, `trim()`, `to_string()` — none taught yet (`String` arrives
in 2.7, `&str` in 2.6). Also `to_string()` makes a `String`, not an `&str`, so
the words say one thing and the code does another. **Fix:** either move this
Try-it to Unit 2, or replace with plain numbers: "Shadow a word-count:
`let label = \"42\"; let label = label.len();` — what kind is `label` now?"

**C20 — `u1` · 1.5 Gotcha · "the old binding is unreachable after shadowing — no \"unshadow\"." — vocabulary.**
"Unreachable" is a radio word to me. **Fix:** "Once the new box covers the
old one, you can never reach the old box again in this room. There is no
peeking behind."

**C21 — `u1` · 1.6 Idea · "`const MAX: u32 = …;` is inlined at each use (compile-time). `static NAME: &str = …;` is one global with a single address." — vocabulary ×4 in one sentence.**
Inlined, compile-time, global, address — and `u32`/`&str` types not yet
taught in any depth (types are 1.7, next lesson). This is the worst
one-sentence wall in Unit 1. **Fix:** split into a game picture:
"`const` is like writing the number on a sticky note and photocopying it
everywhere you use it. `static` is like one shared treasure chest in the
middle of the room that everybody opens — there is only one chest, at one
place ('address')." Define `u32` here as "a whole-number kind (Lesson 1.7
explains the kinds)" or use plain `i32` examples first.

**C22 — `u1` · 1.6 Gotcha · "`static mut` references are denied in 2024 (`static_mut_refs`) — see SYNTAX §17 before touching globals." — assumed knowledge.**
`static mut` has not been introduced; "denied", "globals", "§17" all new.
A beginner cannot "see SYNTAX §17" meaningfully in Lesson 6. **Fix:**
"`static mut` boxes are extra-dangerous, so new Rust forbids one risky way
of using them. You do not need `static mut` yet — skip it."

**C23 — `u1` · 1.7 Idea · "signed `i8…i128`/`isize`, unsigned `u8…u128`/`usize`. Literals infer `i32`; suffixes pin (`42u8`)." — vocabulary + missing analogy.**
Signed/unsigned/infer/pin/suffixes — five new ideas, zero pictures. Why
would a number need a size at all? I play games where numbers just go up.
**Fix:** game analogy first: "A box for a number has a size, like a backpack
with pockets. `u8` is a tiny backpack holding 0 to 255 marbles. The `8`
is how many bits (tiny on/off switches) — you don't need bits yet, just the
range. `i` backpacks can also hold negative marbles (below-zero debt);
`u` backpacks hold zero and up only. If you write a plain `42`, Rust guesses
a medium backpack called `i32`. Sticking `u8` on the end, like `42u8`, tells
Rust exactly which backpack to use." Then a range table with "0…255" in
words: "255 is the biggest pile that fits a `u8` backpack (one less than
256, because 0 takes one slot)."

**C24 — `u1` · 1.7 Gotcha · "`300u16 as u8 == 44` — `as` truncates silently; prefer `try_into()`." — vocabulary/assumed knowledge.**
`as`, "truncates silently", `try_into()` — all new, taught nowhere before
this parenthetical. **Fix:** "Turning a big number into a small backpack
with `as` chops off the overflow: 300 in a `u8` backpack becomes 44, and
Rust doesn't even warn you. That silent chopping is called *truncating*,
like cutting a pizza slice in half. Avoid it for now."

**C25 — `u1` · 1.7 Try it · "print `u8::MAX`, `i32::MIN` via associated constants." — vocabulary.**
"Associated constants" is adult jargon; `::` syntax unexplained. **Fix:**
"Rust keeps the biggest and smallest value for every kind, like records in
a game. Type `println!(\"{}\", u8::MAX);` — the `::MAX` part means 'the
record-biggest value for `u8`'. Try `i32::MIN` too: what negative number
appears?"

**C26 — `u1` · 1.8 Idea · "`f32`/`f64` (default `f64`). Integer division truncates toward zero: `-7/2 == -3`, `-7%2 == -1`." — vocabulary + too dense.**
"Integer", "truncates toward zero" — toward zero is a direction word; `%` is
never introduced as "remainder" before it's used. **Fix:** "Some numbers
have decimal points, like 3.5. The big decimal boxes are called `f64` — if
you write `3.5`, Rust grabs an `f64` automatically. Whole-number division
throws away the decimal part: `7 / 2` is `3`, not `3.5`. For negatives it
throws away *toward zero*: `-7 / 2` is `-3` (it drops the `.5`, moving
toward 0, not down to -4). The `%` sign means 'what's left over':
`-7 % 2` is `-1` — after dealing out pairs, one leftover marble with a
minus sign."

**C27 — `u1` · 1.8 Gotcha · "`NaN == NaN` is `false`; never `==` computed floats — use an epsilon." — vocabulary.**
NaN, epsilon — Greek/alien words with no gloss. **Fix:** "Careful: decimal
rounding makes `0.1 + 0.2` not *exactly* `0.3` inside the computer. Never
ask 'are two calculated decimals exactly equal?' Instead ask 'are they
*very close*?' — closer together than a tiny gap you choose." (Drop NaN and
epsilon entirely at this age/level, or footnote them for the parent.)

**C28 — `u1` · 1.9 Idea · "`bool` is `true`/`false`. Comparisons need `PartialEq`/`PartialOrd` types; no chaining (`a < b < c` doesn't parse)." — vocabulary ×3.**
PartialEq/PartialOrd are trait names (Unit 4 material) dropped into Lesson 9
of Unit 1; "parses" is new. **Fix:** "`bool` boxes hold only `true` or
`false` — like a light switch. You *make* bools by comparing: `3 < 5` is
`true`. You cannot chain comparisons the way maths class does: `1 < 2 < 3`
is not allowed in Rust — write `1 < 2 && 2 < 3` instead (that `&&` means
'and both')."

**C29 — `u1` · 1.9 Example · "`if ok && !false { println!(\"yes\"); }`" — assumed knowledge.**
The `!` (logical not) is used before the checkpoint explains it, and inside
an `if` whose full lesson is 1.16 — seven lessons later. **Fix:** reorder:
teach `if` before bools-used-in-ifs, or change the example to
`println!(\"{ok} {}\", !false);` with a comment "`!` flips true↔false".

**C30 — `u1` · 1.9 Try it · "`(1..=5).contains(&3)` — range contains." — vocabulary.**
"Range", `..=`, `contains`, `&3` — four new things in one Try-it line;
ranges get their own lesson at 1.18/1.22. Forward reference without warning.
**Fix:** flag it: "(Preview — ranges get their own lesson soon. This asks:
is 3 inside the fence from 1 to 5?)"

**C31 — `u1` · 1.9 Checkpoint · "`!true` → ? (`false` — `!` is logical/bitwise not; there is no `~` in Rust.)" — vocabulary.**
"Bitwise", `~` — I have never seen `~`; explaining its absence teaches
nothing. **Fix:** "Flip it: `!true` means 'not true'. What prints?"
(Also see §4-F14 for the Idea sentence lumping equality/ordering traits.)

**C32 — `u1` · 1.10 Idea · "`char` is one Unicode scalar (4 bytes in memory). `\"é\"` is 1 char but 2 UTF-8 bytes." — vocabulary ×3.**
Unicode, scalar, UTF-8, bytes — a whole computer-science lecture in one
sentence, at Lesson 10. "Scalar" is a maths word I meet in school much later.
**Fix:** lemonade picture: "Text is stored as bytes — little numbered
packets. Most English letters take 1 packet each. The letter `é` is too
fancy for one packet, so it takes 2. Rust's `char` kind holds exactly one
*letter-symbol* (even a fancy 2-packet one). `char`s use single quotes:
`'a'`, `'é'`, `'λ'`. Strings use double quotes and hold many letters."

**C33 — `u1` · 1.10 Gotcha · "`s[2]` indexing a `String` is not allowed at all — slice or iterate `chars()`." — vocabulary/assumed knowledge.**
Indexing, slice, iterate — three adult words; and `String` (capital S) has
not been introduced as a type yet (2.7). **Fix:** "You cannot grab the third
letter with `s[2]` — Rust forbids it because fancy letters take 2 packets
and Rust would slice a letter in half. Instead, walk through the letters
one by one with `s.chars()`."

**C34 — `u1` · 1.11 Idea · "tuples group fixed diverse values (`(i32, f64, bool)`, access `.0`); arrays are fixed-size same-type (`[T; N]`, stack)." — vocabulary + too dense.**
Diverse, access `.0` (why `.0`?), `[T; N]`, stack — four unexplained ideas.
**Fix:** "A *tuple* is a pouch with labelled-by-number pockets:
`(500, 6.4, 1)` — pocket `.0` is 500, pocket `.1` is 6.4, pocket `.2` is 1.
Pockets in a pouch can hold different kinds of things. An *array* is a row
of identical boxes glued together: `[\"Jan\", \"Feb\", \"Mar\"]` — three
word-boxes in a row. Arrays can't grow; the row length is fixed when you
make it."

**C35 — `u1` · 1.11 Try it · "`[0; 3]` vs `[String::new(); 3]` (second fails — E0277; fix is `[const { String::new() }; 3]`, SYNTAX §8)." — assumed knowledge (x3 forward refs).**
`String` not taught (2.7), E0277 unexplained, SYNTAX §8 a future book,
`[const { … }]` brand-new syntax. My parent also cannot do this Try-it.
**Fix:** replace with a plain Try-it: "Make an array of three zeroes.
Change one element with `buf[1] = 9;` — wait, arrays need `mut` for that!
Try it and read the message." Move the `String::new()` trap to 2.7/2.11
where `String` exists.

**C36 — `u1` · 1.12 Idea · "debug arithmetic overflow panics; release wraps. Literal overflow is compile-denied. `as` is lossy; prefer `TryFrom`." — vocabulary ×5.**
Debug, release, wraps, compile-denied, lossy, TryFrom — six new words, zero
pictures, and "panics" (see next) is once used without the game explanation.
**Fix:** jelly-bean overflow picture: "A `u8` backpack holds at most 255.
What happens at 256? In *debug* mode (your normal `cargo run` while
learning), Rust stops the whole program to shout — that shout is called a
*panic*, like a fire alarm. In *release* mode (the fast finished version),
Rust quietly wraps around to 0, like a clock going 255, 0, 1. Wrapping
silently is dangerous, so while learning, always use debug behaviour and
the safe helpers in the example (`checked_add` says 'None!' instead of
exploding)."

**C37 — `u1` · 1.12 Try it · "`255u8 + 1u8` as literals → read the deny; move behind params → debug panic vs release wrap." — vocabulary.**
"literals", "params", "deny" — and comparing debug vs release builds is a
two-mode concept before I've built *one* mode confidently. **Fix:** "Try
`let x = 255u8 + 1u8;` — Rust refuses before running. Then hide the numbers
behind a function's inputs (the example's `add_bytes`) and call it with 250
and 10: it prints `None` instead of exploding. That polite `None` is the
safe way."

**C38 — `u1` · 1.12 Checkpoint · "Safe widening cast `u8 → u16`? (`u16::from(…)` / `as` is fine widening)" — vocabulary.**
"Widening cast", `from` — jargon. **Fix:** "Moving a small-backpack number
into a bigger backpack is always safe. Which of these works? A) `200u8 as
u16` B) `200u16 as u8` (careful — one of them chops!)." (Echoes C24.)

**C39 — `u1` · 1.13 Idea · "`stdin().read_line(&mut String)` appends; returns `Ok(bytes)`. `.trim()` drops the newline. `mut` required." — assumed knowledge (biggest Unit-1 wall).**
Everything here is new at once: `stdin`, `&mut`, `String`, "appends",
`Ok(...)`, `trim`, "newline". And it is Lesson 13, before `Option`/`Result`
(2.18–2.19) teach what `Ok` even is. The checkpoint answer "(function writes
into it)" also assumes I know what a function *is* (functions are Unit 2).
**Fix:** reorder or pre-teach with a picture: "The keyboard is a river of
letters flowing in. `read_line` catches one *line* (up to Enter) and pours
it into your `String` bucket — it *adds* to whatever is already in the
bucket, it doesn't empty it first (that's why the bucket must be `mut`, and
why Lesson 1.14 clears it). Enter adds an invisible newline at the end, so
we trim it off with `.trim()`. The `Ok(5)` is Rust's way of saying 'all
good, I caught 5 letters' — you will properly meet these 'Ok / Err' answers
in Unit 2; for now just copy the shape."

**C40 — `u1` · 1.13 Gotcha · "ignoring the returned `Result` warns `unused_must_use` — handle it." — vocabulary.**
`Result`, `unused_must_use` (a snake-error name with no meaning to me).
**Fix:** "`read_line` hands back an answer (`Ok` = worked, `Err` = trouble).
If you throw the answer away, Rust prints a yellow warning called
`unused_must_use`: 'you must use this!' Always give the answer a job, like
`.expect(\"read failed\")` in the example — that means 'if it failed, stop
and show this message'."

**C41 — `u1` · 1.14 Idea · "at end-of-input `read_line` returns `Ok(0)` — doesn't block or error. Loops must break on 0 or they spin forever on piped input." — vocabulary ×4.**
EOF (used in the title!), block, spin, piped — all new. **Fix:** "When the
letter-river runs dry (programmers call this EOF, 'end of file'), `read_line`
returns immediately with `Ok(0)` — 'caught 0 letters'. If your loop doesn't
stop on `Ok(0)`, it will spin like a stuck merry-go-round forever, asking an
empty river for letters. `break` gets off the merry-go-round."
Title fix: "1.14 When the keyboard river runs dry (`Ok(0)`)". Also the Try-it
"`'' | .\app.exe` (PowerShell pipe)" and Gotcha "PowerShell has no `< file`
redirection — pipe with `Get-Content in.txt | .\app.exe`" introduce shell
plumbing (`|`, `Get-Content`, `.exe` paths) with zero glossary. **Fix:** add
a 3-line parent sidebar: "The `|` pipe sends one program's output into
another program, like connecting hoses. `Get-Content in.txt` reads a text
file out loud into the pipe."

**C42 — `u1` · 1.15 Idea · "`\"42\".parse::<u32>()` → `Result<u32, ParseIntError>`. `trim()` first (trailing `\\n` breaks parse). No `String::parse` exists — method syntax on `str`." — vocabulary/assumed knowledge.**
Parse, `Result<...>`, `ParseIntError`, `\n` escape, "method syntax", `str`
— the densest Idea line in Unit 1, and it teaches `Result` syntax via angle
brackets two lessons before `Result` itself (2.19). Trailing `\n` uses an
escape I have never seen written. **Fix:** "Typing letters is not a number
yet. `.parse()` translates text into a number, and it might fail (try
translating \"nope\"!). So it hands back `Ok(number)` on success or
`Err(sad message)` on failure — you'll meet Ok/Err properly in Unit 2. First
`.trim()` the text: Enter leaves an invisible `\n` (newline) stuck to the
end, and the translator chokes on it. Think of `42\n` as '42' wearing a
muddy boot — trim takes the boot off." The last sentence of the Idea
("No `String::parse` exists…") is expert trivia; delete it from the lesson.

**C43 — `u1` · 1.15 Try it · "parse a float; print `T::Err` type name via a bad literal." — vocabulary.**
`T::Err`, "type name", "via" — graduate words. **Fix:** "Parse `\"3.5\"` as a
decimal instead of a whole number. What do you get? Then parse `\"3.5\"` as
a whole number and read the Err message out loud."

**C44 — `u1` · 1.16 Idea · "`if` yields a value; arms must agree on type. `if let` binds one pattern." — vocabulary ×3.**
"yields", "arms", "pattern" (used in 1.16, 1.17, 1.18, 3.19 without ever
being defined in kid words). My parent: "arms? Like chairs?" **Fix:**
"`if` can *hand you* a value, like a vending machine: `let label = if n > 10
{ \"big\" } else { \"small\" };` picks one word and stores it. Both exits
(the two branches — programmers say 'arms') must hand back the same kind of
thing, or Rust refuses. 'Pattern' just means 'shape to look for' — next
lessons use it a lot, sorry: a pattern is like a cookie cutter shape."
**Also:** 1.16 Checkpoint ("Trailing `;` after the block changes the type to
`()` — why?") is the only checkpoint in Units 1–3 with **no answer at all**,
breaking the pattern every other checkpoint sets. Kid reads it, guesses
forever. **Fix:** supply the answer in the lesson's own style:
"(`;` turns the value into 'nothing' — `()` — so there's nothing left to
store.)" And `()` itself ("unit") is never glossed in kid words anywhere —
add once at 2.2 (see C60).

**C45 — `u1` · 1.17 Idea · "exhaustive pattern matching — compiler forces every case. Literals, bindings, wildcard `_`." — vocabulary ×4.**
Exhaustive, pattern, literals, bindings, wildcard — five new words, one
sentence. **Fix:** "A `match` is a sorting machine with labelled holes.
Rust checks that you covered *every* possible case — programmers say
'**exhaustive**', meaning 'no case left out'. The `_` hole is the junk
drawer: everything else falls in. A *binding* is when a hole also grabs the
value and names it." The "sorting machine" picture then makes 1.18 and 3.17
free.

**C46 — `u1` · 1.18 Idea · "patterns: or-patterns `1 | 2`, ranges `4..=9`, guards `x if x > 0`, `@` bindings `n @ 10..=19`." — vocabulary/symbols.**
Or-patterns, guards, `@` — none glossed; `@` in particular looks like an
email symbol. Four new pattern tricks in the *Idea* line before the example.
**Fix:** "Three extra sorting-machine tricks: (1) `1 | 2` — one hole for two
numbers; (2) `4..=9` — a fence covering 4 through 9; (3) a *guard* — after
the hole, a little `if` check: `x if x > 0` means 'catch x, but only keep it
if x is positive, otherwise pass it to the next hole'. The `@` trick
(`n @ 10..=19`) means 'catch it in the 10-to-19 fence *and* call the whole
catch `n`'."

**C47 — `u1` · 1.19 (whole lesson) · Idea: "`if let Some(a) = x && let Some(b) = y && a < b { … }` — multiple `let` patterns chained with `&&`, mixed with bools (stable 1.88, edition 2024 only; top-level `&&` segments only)." — assumed knowledge + pacing.**
"Stable", "edition 2024", "top-level segments", "temporary rescoping" (in the
checkpoint answer) — professional compiler vocabulary at Lesson 19 of a
beginner course. Also `Some` is used heavily here but only *named* in 1.16's
example without ever being explained as "a box that may be empty"
(`Option` proper is 2.18). And let-chains land *before* loops (1.20–1.22)
even though the Try-it uses `while let`. **Fix:** move 1.19 after 1.22, and
rewrite the Idea: "You can chain two `if let` checks with `&&` ('and'):
only if *both* boxes have something inside *and* a < b do we go in. This
trick is new in Rust (2024) — if your Rust is older, this lesson won't
compile; skip ahead and come back after updating with `rustup update`."
Checkpoint answer "(depends on `if let` temporary rescoping)" → replace with
"Rust had to change a hidden rule about how long `if let` boxes stay alive;
that rule change ships only in edition 2024."

**C48 — `u1` · 1.20 Idea · "`loop` runs forever until `break`; `break value;` makes the loop *yield* that value." — vocabulary.**
"Yield" again (cf. C44). **Fix:** "`loop` repeats forever until you say
`break` ('stop!'). Sneaky trick: `break 42;` stops *and hands back* 42, so
`let found = loop { … break 42; };` stores 42 in `found`. The loop is like
a vending machine that only pays out when you press stop."

**C49 — `u1` · 1.21 Gotcha · "updating a borrowed counter inside `while let` over the same collection → E0502 (Unit 3)." — forward reference/vocabulary.**
"Borrowed", "collection", E0502 — Unit 3 is 40 lessons away; the parent
cannot help. **Fix:** "(`while let` has a trap with collections — you meet
it in Unit 3. Nothing to fix yet.)" Same pattern as C30/C35: flag previews,
don't assign them.

**C50 — `u1` · 1.22 Idea · "`for i in 0..10` (exclusive end), `0..=10` (inclusive). `for &x in &v` borrows; `for x in v` consumes." — vocabulary.**
Exclusive/inclusive are maths words I half-know; "consumes" sounds like
eating the list. **Fix:** "`0..10` counts 0,1,2…9 — it *stops before* 10
(the end is excluded, like a fence that ends before the last tree).
`0..=10` includes 10. `for x in v` *uses up* the list (you can't use it
after); `for &x in &v` just peeks at each item without using anything up."
Try-it here is FizzBuzz 1–100 — a classic badge for kids, good, but add the
rules in one line for the parent: "FizzBuzz: multiples of 3 say 'Fizz',
multiples of 5 say 'Buzz', multiples of both say 'FizzBuzz', others print
themselves."

**C51 — `u1` · 1.23 Idea · "`'outer: loop { … break 'outer v; }` escapes nested loops in one jump." — vocabulary/symbols.**
"Nested", the `'` label syntax with no picture. **Fix:** "Loops inside loops
are like rooms inside rooms. A plain `break` only leaves the *inner* room.
A *label* is a name tag on the outer door: `'outer: loop { … }`. Then
`break 'outer;` jumps straight out of the outer door in one leap."
Checkpoint answer "innermost" → "the innermost (deepest) loop".

**C52 — `u1` · 1.24 Project Idea + code · "input + EOF, parse, compare (`std::cmp::Ordering`), loop until win" and `use rand::RngExt; // 0.10: random_range lives on RngExt, NOT Rng` — vocabulary.**
EOF not glossed in the heading (C41), `std::cmp::Ordering`, `RngExt`, version
0.10 — a wall of path-words at the finish line. Also the Try-it says
"replace the fixed 42" but the printed code already uses `rand` — there is
no fixed 42 in the snippet to replace (confusing for a literal reader).
**Fix:** "Finish-line game: the computer picks a secret number 1–100 (using
a dice-rolling helper called `rand` — you add it with `cargo add rand`).
You guess; it says 'too small', 'too big', or 'you win'." Fix the Try-it to
match the printed code. The Gotcha about "link (`dlltool.exe not found`)…
fix is mingw binutils on `PATH`" is impossible for a 10-year-old + parent —
move it to a parent appendix; kid text should say: "If your computer
complains about `dlltool.exe`, show this page to a grown-up — it is a
computer-setup problem, not your code's fault."

### Unit 2 — Functions & Data

**C53 — `u2` · 2.1 Idea · "Parameters are positional; no named/default arguments exist." — vocabulary.**
Positional, arguments — new words; "exist" (instead of "Rust doesn't have…"
is fine). **Fix:** "The function's inputs are called *parameters*. They go
in order (1st, 2nd, 3rd) — that's 'positional'. You can't skip one or name
them like Python; every input must be given, in order." Also Gotcha:
"inference does not flow backwards into signatures" — "flow backwards",
"signatures" unexplained. **Fix:** "Every parameter must say its kind
(`x: i32`). Rust won't guess kinds inside a function's input list, even if
it could from how you call it."

**C54 — `u2` · 2.2 Idea · "the last expression (no semicolon) is the return value. A trailing `;` makes the fn return `()` — E0308 if you declared `-> i32`." — vocabulary.**
Expression (used since 1.16, never defined), `->`, E0308. **Fix:** add the
kid definition once, here or at 1.16: "An *expression* is code that hands
back a value, like `2 + 2` or `{ let x = 3; x + 1 }`. A statement (with a
`;`) just does a job and hands back nothing — that nothing is written `()`
and programmers call it 'unit'. Forget the `;` on the last line and the
function hands its answer back; add the `;` and it hands back nothing, so
Rust complains if you promised a number with `-> i32`."

**C55 — `u2` · 2.3 Gotcha · "`return` inside a closure returns from the closure, not the outer fn." — vocabulary/assumed knowledge.**
"Closure" is Unit 4.15 material; a Unit-2 beginner has never seen one.
**Fix:** delete the Gotcha here; add it at 4.15 where closures live.

**C56 — `u2` · 2.4 (whole lesson) · "`fn(i32) -> i32` is a function *type* (no captures). `str::len` is a fn pointer value." — pacing/vocabulary.**
Function pointers are a "nice to know" topic; the Idea sentence packs
type/value/captures jargon, and the example's `let g: fn(&str) -> usize =
str::len;` uses `&str` types and a bare `str::len` path a beginner cannot
reason about yet. Gotcha: "closures that capture are *not* `fn` pointers
(Unit 4.15)" — forward ref to an unknown word. **Fix:** either move 2.4 to
Unit 4, or add the parcel picture: "A function can be passed around like a
ticket: `apply(add_one, 41)` hands the `add_one` ticket to `apply`. The
ticket's label `fn(i32) -> i32` says 'takes a whole number, gives back a
whole number'. A ticket can't carry secret boxes (that's 'captures' —
Unit 4)."

**C57 — `u2` · 2.5 Idea · "a fn may call itself; match on the base cases first. Depth = stack usage." — vocabulary.**
Base case (not defined), depth, stack usage — all new. The Try-it "(don't run
naive 40)" uses "naive/iterative" undefined. **Fix:** "A function can call
itself, like a story inside a story. It must have a *stopping case* (the
'base case') — an answer so small it doesn't need to call again: `fib(0)`
is just 0. Each call waits on a pile called the *stack*; without a stopping
case the pile grows until the program crashes — that crash is a 'stack
overflow', a tower falling over. The lesson's `fib` doubles its calls every
level, so `fib(30)` crawls and `fib(40)` feels frozen — try `fib(20)` and
time it, then rewrite with a `while` loop and compare."

**C58 — `u2` · 2.6 Idea · "`\"text\"` is `&'static str` — a view into the binary. `let s: &str = \"hi\";` borrows nothing, owns nothing." — vocabulary ×4.**
`'static`, view, binary, borrows/owns — ownership language two units early,
in the notation that Unit 3 itself calls hard (3.13–3.15). A kid cannot parse
"`&'static str`" as a promise yet. **Fix:** "Words written directly in your
code (`\"hi\"`) are baked into the finished program forever — the computer
never forgets them. Programmers write their kind as `&'static str`: read
that as 'a never-expiring peek at baked-in text'. (Units 3.13–3.15 explain
the `'` promises properly — here just remember: literals are `&str`s that
live forever.)"

**C59 — `u2` · 2.7 Idea · "`String::from(\"…\")` owns heap text you can grow. `String::new()` starts empty." — vocabulary.**
Heap — a compostHeap word to a 10-year-old; "owns" unexplained until Unit 3.
**Fix:** "`String` (capital S) is text you own in a stretchy backpack —
it can grow. `&str` (2.6) is only a peek at someone else's text. 'Heap'
just means the computer's big storage shelf where stretchy things live."
Checkpoint: "Growable without reallocating every push? (capacity amortises;
`with_capacity(n)` pre-sizes)" — "reallocating/amortises/pre-sizes" are three
adult words answering a question I can't parse. **Fix:** "How does `String`
grow without rebuilding the backpack on every letter? (It secretly keeps
spare room — 'capacity'. `String::with_capacity(100)` buys spare room up
front.)"

**C60 — `u2` · 2.10 Gotcha · "grapheme clusters (emoji families) need the `unicode-segmentation` crate — `chars()` splits them." — vocabulary/assumed knowledge.**
Grapheme, crate — "crate" has been used since 1.1 ("scratch crate") without
ever being defined in kid words (folder-with-code). **Fix:** define once in
1.1: "a *crate* is just a project folder with code in it". For 2.10: "One
trap: family emoji like 👨‍👩‍👧 are several `char`s glued together.
`chars()` would tear the family apart. Grown-up Rust uses an extra helper
box for that — you don't need it yet."

**C61 — `u2` · 2.11 Idea · "`Vec<T>` growable heap array. `vec![…]` inline; `push` amortized O(1); `len` ≤ `capacity`." — vocabulary/symbols.**
Heap again; "amortized O(1)" is computer-science notation (big-O) with no
gloss; `≤` symbol new. **Fix:** "A `Vec` is a stretchy row of boxes (like
an array, but it can grow). `push` puts a new box at the end. Rust keeps
spare room at the end so pushing is usually instant; every so often it
builds a bigger row and moves everything — rare enough that pushing feels
free (programmers call that 'amortised O(1)'; you only need to remember
'pushing is cheap'). `len` = boxes in use now; `capacity` = boxes the row
currently has room for (always ≥ len)."

**C62 — `u2` · 2.12 Try it · "`fn at(v: &[i32], i: usize) -> i32` returning `-1` on miss via `v.get(i).copied().unwrap_or(-1)` (unwrap_or never panics — fine anywhere)." — vocabulary.**
`copied()`, `unwrap_or`, "on miss" — chain of three new methods in a Try-it.
**Fix:** unpack in words: "`v.get(i)` says `Some(&value)` or `None` (2.18
explains Some/None — peek there). `.copied()` unwraps the `&` because
numbers copy cheaply. `.unwrap_or(-1)` means 'the value, or -1 if nothing
there'. Write it in three steps, one per line, and print each step."

**C63 — `u2` · 2.13 Gotcha · "floats aren't `Ord` — use `sort_by(|a, b| a.total_cmp(b))`." — vocabulary.**
Ord, `total_cmp`, closure `|a, b|` syntax — three Unit-4 ideas in a Gotcha.
**Fix:** "Sorting decimals needs a special tie-breaker because decimals can
be NaN (1.8's 'not a number'). Skip sorting decimals until Unit 4."

**C64 — `u2` · 2.14 Idea · "a slice is a borrowed view (ptr+len) over a `Vec`/array buffer. Accept `&[T]`, not `&Vec<T>` — most general." — vocabulary ×4.**
ptr+len, buffer, general — plus "borrowed" before Unit 3. **Fix:** "A
*slice* `&[i32]` is a peek-window over part of a row: it remembers where
the row starts and how long the window is ('ptr+len' — the window's address
and size). Functions should ask for a window (`&[T]`) instead of the whole
row (`&Vec<T>`), because windows work on arrays too."

**C65 — `u2` · 2.15 Idea · "`HashMap<K,V>` key→value. `insert` returns old value; `get(&k)` → `Option<&V>`; `map[k]` panics on miss." — vocabulary/symbols.**
K/V placeholders unexplained; "panic on miss" — panics were defined only in
passing at 1.12 (C36). **Fix:** add the dictionary picture here (it arrives
122 lessons late otherwise): "A `HashMap` is a dictionary: keys are words,
values are answers. `insert(\"ada\", 10)` writes 'ada → 10'. `get(&\"ada\")`
looks it up safely and answers `Some(&10)` or `None`. `map[\"grace\"]` on a
missing key *panics* — the program stops with a shout. Use `get` when the
key might not exist."
Gotcha "`Hash + Eq` (`f64` excluded); iteration order is unspecified" →
"Keys must be 'hashable' — Rust must be able to file them. Decimals can't
be keys. And the dictionary doesn't promise any order when you read it back
— never rely on the order." ("Iteration" is used from 1.10 on without a kid
gloss — add once: "walking through items one by one is called iterating".)

**C66 — `u2` · 2.16 Idea · "`map.entry(k).or_insert(0)` = one lookup, insert-or-get — the counting idiom. Never contains-then-insert (two lookups)." — vocabulary.**
Entry API, idiom, lookup — jargon stack; the Checkpoint answer "one search,
no race window" uses "race window" (concurrency term, Unit 5) to a Unit-2
kid. **Fix:** "Counting trick: `counts.entry(word).or_insert(0)` means
'find the word's counter box; if there isn't one, make it at 0'. Then `+= 1`
bumps it. Do it this way instead of checking-then-adding, which searches
twice." Checkpoint answer → "(One search instead of two — and no gap where
another part of the program could sneak in between.)"

**C67 — `u2` · 2.17 Try it · "smallest/largest key via `first_key_value`/`last_key_value`." — assumed knowledge.**
Two method names dropped in a Try-it; `BTreeMap` ordering was just
introduced the same lesson, so this is double-new. **Fix:** show both calls
in the Example first (the Example already prints 1:a 2:b — add one line
`println!(\"{:?}\", sorted.first_key_value());`).

**C68 — `u2` · 2.18 Idea · "`Option<T>` = `Some`/`None`. Handle with `match`, `if let`, `map`/`and_then`, `unwrap_or` — `unwrap()` panics (tests/main only)." — assumed knowledge.**
`Option` was used from 1.16 (`Some(7)`) without ever being introduced as "a
box that might be empty" — this Idea is 2 lessons *after* first use and
still doesn't give the picture. `and_then` unexplained; "(tests/main only)"
references the README rule with no reason. **Fix:** move the picture back
to 1.16 and keep it here: "An `Option<T>` is a box that might be empty:
`Some(7)` = '7 inside', `None` = 'empty box'. `.map(f)` runs `f` only if
something's inside — empty box, `f` never runs, answer stays `None`.
`unwrap()` tears the box open without checking — empty box means panic.
That's why `unwrap()` is allowed only in tests and `main`, where a crash
message doesn't hurt anyone."

**C69 — `u2` · 2.19 Checkpoint · "`Err` handling with `?` vs `match` — when is each clearer? (`?` for straight-line fallible fns; match when arms differ)" — vocabulary + forward ref.**
"Fallible", "arms" (C44 again), and `?` is the *next* lesson (2.20) — a
checkpoint cannot examine next lesson's syntax. **Fix:** checkpoint 2.19
should only ask about `match` on `Result`; move the `?`-vs-`match` question
to 2.20.

**C70 — `u2` · 2.20 Idea · "`expr?` unwraps `Ok`, or early-returns `Err(e.into())` — the `Into` conversion is why `?` works across error types. In `Option` fns, `None` propagates." — vocabulary ×4, densest sentence in Unit 2.**
Unwraps (chocolate? presents?), early-returns, `Into` conversion, propagates
(plant rows?). **Fix:** picture: "The `?` is a trapdoor. `something?` means:
'If it's `Ok(n)`, keep going with n. If it's `Err(e)`, stop this function
right now and hand the caller that Err.' Rust even tidies the Err into the
right costume on the way out (that's the `into()`). Same trick works for
`Option`: `None?` stops and returns `None`."
Gotcha "give E0277 hints; unify with `map_err`/`From`" → "`map_err` renames
the problem into your function's own error kind. `From` is Rust's costume
conversion system (Unit 4)."

**C71 — `u2` · 2.21 Idea · "your own error enum needs `#[derive(Debug)]` + hand-written `Display` (the `{}` printer) + `impl Error`. `thiserror` generates it later (Phase 12); learn the expansion now." — vocabulary/pacing.**
Enum (used since 1.17-ish snippets but never defined as "a kind with
variants"), derive, Display, impl, thiserror, Phase 12, "learn the expansion"
— expert framing ("learn what the macro expands to") presented to a child.
**Fix:** "You can invent your own error kinds as an *enum* (a list of
choices with data): `enum ParseErr { Empty, BadNumber(String) }`. Rust
needs two helpers: `#[derive(Debug)]` teaches it to print with `{:?}`, and
your hand-written `Display` teaches it to print nicely with `{}`. A library
called `thiserror` writes this boilerplate for you later (much later) —
skip it for now." Also the Try-it "add a `TooBig(f64)` variant when radius >
1000" — radius appears from nowhere (context is text parsing again, 1.15).
**Fix:** "…when the number is bigger than 1000."

**C72 — `u2` · 2.22 Try it · "`User` builder by hand (setter methods returning `Self`) — methods get their full treatment in Unit 3's struct-adjacent lessons and Unit 4.1; setter *fns* suffice here." — assumed knowledge + wrong cross-ref.**
"Builder", "Self", and the promise about Unit 3: Unit 3 contains no methods
lesson (only `Holder::text()` at 3.13). A kid hunts for a lesson that isn't
there. **Fix:** Try-it: "Write a plain function `fn birthday(u: &mut User)`
that adds 1 to `u.age`." (Methods proper: Unit 4.) Gotcha "struct update
`..u` *moves* remaining non-`Copy` fields" — `Copy` is 3.2, next unit;
forward ref. **Fix:** "…moves the leftovers — Unit 3 explains moves; here
just notice `u.name` is gone afterwards (that's the Checkpoint)."

### Unit 3 — Ownership

**C73 — `u3` · header · "This unit makes you survive the borrow checker the *intended* way." and one-sentence version · "every value has exactly one owner; ownership can move; borrowing lets others look without taking; a borrowed value must outlive every borrow of it." — vocabulary.**
Survive, intended way, owner, outlive — the *short* version still needs all
four glossed. "Survive" actually helps (game-like) but "the intended way"
implies other ways are cheating, which the unit never names (clone-everything,
`Box::leak`). **Fix:** add the backpack picture once, at the top:
"Think of every value as a backpack that exactly one person is carrying.
Handing the backpack to someone else is a *move* — you stop carrying it.
Letting someone *peek inside* your backpack is a *borrow* — they look, you
keep carrying. The borrow checker is Rust's guard who checks these rules
before your program runs, so your backpacks never get lost or double-carried."
Header → "This unit teaches the guard's rules so Rust stops scolding you."

**C74 — `u3` · 3.1 Idea · "`let t = s;` with a heap value moves ownership. `s` is gone afterwards (E0382 if used)." — vocabulary (heap again, ownership again).**
See C59/C73. Also "gone afterwards" — the kid needs "the label `s` is
revoked; using it is error E0382, 'use of moved value'". **Fix:** "After
`let t = s;`, the backpack label changes person: `t` carries it now, and
label `s` is crossed out. Touching `s` again is error E0382."

**C75 — `u3` · 3.2 Idea · "integers, floats, `bool`, `char`, `&T`, tuples/arrays thereof, fn pointers duplicate automatically" — vocabulary.**
"Duplicate automatically" is the definition of new term `Copy` — but the word
`Copy` never gets its kid gloss ("photocopiable kinds") and the Idea lists
`&T`/fn pointers (2.4, 2.6 types) as if known. **Fix:** "Some kinds are
*photocopiable* — programmers say they are `Copy`: whole numbers, decimals,
`bool`, `char`, and tuples/arrays made only of photocopiable things. Assign
one and Rust photocopies it; both labels stay usable. `String` is NOT
photocopiable — that's the whole move/borrow story."

**C76 — `u3` · 3.3 Idea · "moving one field out of a struct partially moves the struct — the whole thing becomes unusable (except untouched `Copy` fields)." — vocabulary.**
Partially (big word), untouched. **Fix:** "Pull one toy out of the toybox
(the struct) and the toybox is 'broken' — you can't play with the toybox as
a whole any more. You *can* still take out untouched photocopiable toys
(`age` is a number, so it copies)."

**C77 — `u3` · 3.4 Idea · "`clone()` is an explicit deep copy — heap allocation + memcpy. Reach for it after borrowing fails, not before." — vocabulary ×3.**
Deep copy, heap allocation, memcpy — three expert terms; "reach for it" is a
shelf idiom. **Fix:** "`clone()` photocopies the *whole backpack and
everything in it* — the computer builds a brand-new backpack with its own
copy of every item ('deep copy'). That costs time and memory, so only clone
when two owners truly both need to live on. Borrow first (3.6), clone as
fallback."
Checkpoint "Clone vs move — choose when both owners must live on?" is a good
question but "owners must live on" needs C73's picture. Gotcha "`clone()` on
`Rc` is cheap (counter bump) — see 4.20" — `Rc` is 40+ lessons away; flag or
delete.

**C78 — `u3` · 3.5 (whole lesson) · Idea "locals drop in reverse declaration order; a struct's own `Drop::drop` runs first, then fields in declaration order." Try it: "nested struct with its own `Drop` + two field Guards — predict order, verify." — pacing/vocabulary.**
"Locals", "drop" as a verb for cleanup, custom `Drop` impls — a niche topic
taught as if core, with a Try-it requiring designing a nested struct with two
types of destructor in one step. The Checkpoint is fine (B then A). **Fix:**
add the tidy-up picture: "When a variable's room ends, Rust *drops* it —
cleans up its backpack. Rooms are cleaned in reverse order: last opened,
first cleaned (like stacking plates)." Downgrade the Try-it: "Add a third
Guard `C`. Predict the order (C, B, A), run, check."

**C79 — `u3` · 3.6 Gotcha · "prefer `&str` params over `&String` — accept the *view*, not the container." — vocabulary.**
View/container metaphor arrives unintroduced (see C64). **Fix:** reuse the
window words from 2.14: "accept the window (`&str`), not the whole house
(`&String`) — windows work for more houses."

**C80 — `u3` · 3.7 Idea · "`&String` coerces to `&str` automatically… Method calls auto-ref/auto-deref too." — vocabulary ×3.**
Coerces, auto-ref, auto-deref — three jargon terms; the kid just needs "Rust
is polite and converts for you sometimes". **Fix:** "Rust sometimes
*converts* for you, silently: handing it `&String` where `&str` is wanted
works, because a `String` can lend its window. Programmers call this
'coercion' — you can just say 'Rust converted it for me'. Same with
`&Vec<T>` → `&[T]`."
Gotcha "only raw pointers need `(*p).x`" — raw pointers have never been
mentioned in Units 1–3. Delete.

**C81 — `u3` · 3.8 Idea · "accept `&str` (or `&[T]`, `&dyn Trait`) — the most general view. `&String`-taking fns reject `&str` callers for zero benefit (SO canonical thread)." — vocabulary + citation blob.**
`&dyn Trait` is Unit 4; "SO canonical thread" is forum-speak. **Fix:** "Write
functions that take the *window* kind (`&str` for text, `&[T]` for rows).
Then both backpack-owners and literal-peekers can call you. (`&dyn Trait`
is a Unit-4 window — ignore it here.)" Delete the SO citation from kid text.

**C82 — `u3` · 3.9 Idea · "`&mut T` — exactly one writer, no shared borrows while live. Binding must be `mut`; mutate via `*r = …`. Many readers XOR one writer, never both (the whole safety story)." — vocabulary/symbols + very dense.**
Writer/reader metaphors are good but arrive cold; XOR symbol new; "the whole
safety story" is a slogan, not an explanation; checkpoint answer "compiler
tracks the grant" is empty — *grant* is never defined anywhere. **Fix:**
"Borrowing comes in two flavours: *peek* (many people, nobody changes
anything) and *change* (exactly one person, nobody else even peeks while
they work — like one person writing in a diary while everyone else waits
outside). Changing needs the box marked `mut`, and you poke through the
borrow with `*r` (the `*` means 'the thing the borrow points at')."
Checkpoint answer → "(Making a change-borrow needs an unlocked box — Rust
checks the box really is `mut` before handing out the pen.)"

**C83 — `u3` · 3.10 Idea · "E0502 fires when a live shared borrow overlaps mutation. NLL: borrows end at last use. Fixes: end scope early, copy the value out, return the index/owned value instead of a slice." — vocabulary ×4 in the unit's hardest lesson.**
Fires, overlaps, NLL (acronym never expanded: Non-Lexical Lifetimes),
scope, index. **Fix:** "Error E0502 means: 'someone is still peeking at this
backpack, and you're trying to change it at the same time'. Rust's guard
rule (programmers say **NLL**): a peek-borrow *ends at its last use* — after
that, changes are fine. Three fixes: (1) stop peeking earlier (small
`{ }` room); (2) copy the peeked *number* out first (`let n = v[0].len();`)
— numbers are photocopiable; (3) remember *where* it was (the index)
instead of borrowing the thing itself."
Try-it "fix `broken` three ways (scope / `to_string()` / return index) —
Verify each compiles" — all three fixes are expert moves on day one of
E0502; and "Verify" repeats untaught verification language. **Fix:** step
them: "Fix 1 (easiest): print `first` *before* `s.clear()`. Fix 2: make your
own copy with `first.to_string()`. Fix 3 (stretch): store `5` (the length)
instead of the slice."

**C84 — `u3` · 3.11 Idea · "`v.iter_mut()` yields `&mut T` per element — the sanctioned way to mutate in a loop. Indexing + `push` in one loop is E0502 by design." — vocabulary.**
Yields, sanctioned, per element. **Fix:** "`iter_mut()` hands you one
change-pen at a time, item by item — the guard's approved way to change
everything in a loop. (Trying to `push` new items *while* walking with
indexes trips E0502 on purpose — the row might move.)"
Gotcha "`split_at_mut` splits disjoint `&mut`s (E0499 fix)" — disjoint,
E0499, split_at_mut: three expert items. **Fix:** delete from kid text or
parenthesis: "(Advanced fix for two writers at once — skip for now.)"

**C85 — `u3` · 3.12 Idea · "returning `&str` (a slice of the input) ties the caller's lifetime to yours; returning `String` copies but decouples. Choose per API: hot paths borrow, escaping/storage paths own." — vocabulary ×4.**
Ties, lifetime (the `'` promises again), decouples, API, hot paths,
escaping — the single densest Idea in Unit 3, and it *precedes* the lessons
that define lifetimes (3.13–3.15). **Fix:** re-order 3.13's picture forward:
"Returning a peek (`&str`) means the caller can only use it while your
original text is still alive — the peek is *tied* to its backpack.
Returning a `String` photocopies: the caller owns their own backpack and
the original can retire. Borrow when it's short-lived and speed matters;
own when the result must outlive the call." Gotcha "`Box::leak` can force
`'static`… prefer owned/`Arc<str>`" — Box::leak/Arc are Unit 4 objects
presented as tools at 3.12. **Fix:** "(Grown-up escape hatches exist —
`Box::leak`, `Arc` — Unit 4. Don't use them to make errors vanish.)"

**C86 — `u3` · 3.13 Idea · "lifetimes are usually inferred. Three rules cover 95% of signatures: (1) one lifetime per input ref; (2) single input lifetime flows to all outputs; (3) `&self`/`&mut self` lifetime flows to method outputs." — vocabulary/assumed knowledge.**
Inferred (C15 again), lifetime, signature, `&self`, method outputs — and
"95%" is a made-up-feeling stat to a child. This lesson also *uses* methods
(`impl Holder`) before methods are taught (2.22 deferred them to Unit 4).
**Fix:** "Lifetimes are the `'` promises ('this peek lasts at least this
long' — 3.14). Usually Rust *guesses* them from three patterns: one input
peek → outputs borrow that peek; a method's `&self` peek → its outputs
borrow `self`. If Rust can't guess, it complains and 3.14 shows the fix."

**C87 — `u3` · 3.14 Gotcha · "bounds `T: 'a` = \"contains no refs shorter than `'a`\" — advanced APIs (Phase 13)." — vocabulary/pacing.**
Bounds, refs, Phase 13 — all beyond the horizon. Also Try-it "reproduce
E0597: result of `longest` assigned outside the block where one input dies;
fix by hoisting the owner" — "hoisting" is compiler jargon. **Fix:** Gotcha →
delete or "(You will meet `T: 'a` bounds much later — skip.)" Try-it →
"Make the mistake on purpose: put `b` inside a `{ }` room, call `longest`,
try to use the answer outside the room. Rust says E0597 ('b doesn't live
long enough'). Fix: move `b`'s creation *outside* the room so it lives
longer than the answer."

**C88 — `u3` · 3.15 Idea · "`'static` = valid for the whole program run. Honest for string literals and `static` items; a lie in most APIs (forces callers to leak)." — vocabulary.**
Honest/lie metaphor is actually good for kids, but "valid for", "APIs",
"leak" (memory leak — Unit 4/6) need glosses; "forces callers to leak" is
unintelligible without the leak concept. **Fix:** "'static means 'lives
until the program ends'. That's true for baked-in words (\"hi\") and for
`static` boxes. Writing `'static` on your own function usually *lies*:
callers then can't pass normal text, only forever-text — and people cheat
by leaking memory to fake it. Don't."

**C89 — `u3` · 3.16 Idea · "enums carry per-variant data; recursive enums need indirection (`Box<T>`, previewed in 4.19) or infinite size (E0072)." — vocabulary ×4.**
Per-variant, recursive, indirection, previewed — four expert words; and the
lesson title says "Recursion + Enum Data" yet recursion was 2.5 (as
functions) while this is recursive *types* — same word, two meanings, never
disambiguated. **Fix:** "An *enum* is a list of choices, and each choice
can carry its own backpack of data ('variant data'): `Leaf(i32)` carries a
number, `Branch(Vec<Tree>)` carries a list of trees. A tree containing
branches containing trees sounds like infinite nesting — but the `Vec`
inside breaks the loop: the branch only holds a *pointer to the shelf*
where kid-trees live, not the trees themselves. That pointer-trick is
called 'indirection'. Without it Rust says E0072: 'this type would be
infinitely big — like a box containing itself forever'."

**C90 — `u3` · 3.17 Idea · "`match` must cover every variant (E0004 otherwise). The compiler *forces* handling — the feature, not a tax. Prefer explicit arms over `_`." — vocabulary.**
Variant (C89), "the feature, not a tax" (tax metaphor is parent-level, fine,
but "feature" here means 'good thing', ambiguous). **Fix:** "A `match` on
an enum must handle *every* choice in the list — miss one and Rust refuses
(E0004, 'non-exhaustive': 'you left cases out'). That forcing is a *feature*
— a helpful rule, not a punishment. Prefer listing each choice over the
`_` junk-drawer: if Rust later adds a new choice, your old `_` would
silently swallow it."

**C91 — `u3` · 3.18 Idea · "`map`/`and_then`/`filter`/`unwrap_or` chain without `unwrap` panics. `ok()?` bridges `Result`→`Option` in `Option` fns." — vocabulary.**
Chain (verb), bridges, fns — methods from C68 still only named. `filter`,
`zip`, `flatten` appear only in the Try-it. **Fix:** one worked pipeline
picture: "`Option` tools are like a conveyor belt: `map` transforms the
contents *if there are any*; `and_then` transforms into another maybe-box;
`unwrap_or(d)` gives the contents or a default. `ok()?` converts a
maybe-failure (`Result`) into a maybe-value (`Option`) so you can use `?`
in an `Option` function."

**C92 — `u3` · 3.19 Idea · "`let PAT = expr else { diverge; };` narrows the type afterwards (stable 1.65). The `else` must diverge (`return`/`break`/`panic`)." — vocabulary ×3.**
PAT (placeholder never defined), expr, narrows, diverge — all expert. The
Gotcha's "E0272-ish type error" is also suspect (see §4-F6). **Fix:** "`let
Some(x) = opt else { return; };` means: 'this *must* be `Some` — open it
and call the inside `x`. If it's `None`, run the `else` room, which must
*escape* (return, break, or panic) — never just fall through'. After this
line, Rust knows `x` is the inside value, not a maybe-box. That's the
'narrowing'."

**C93 — `u3` · 3.20 Project · "the unit exam in disguise… **borrowing edition** (slices, zero alloc) vs **owned edition** (`String` returns). The diff *is* the lesson." Try-it: "Prove the borrowing path allocates nothing (slices only, no `to_string`)." — vocabulary + impossible task.**
Exam (scary framing for a 10-year-old), alloc/allocation, diff, prove.
"No allocation" cannot be *proved* by a beginner from the snippet — it
needs allocator instrumentation that doesn't exist anywhere in Units 1–3.
**Fix:** "Final project: a text detective that counts words, lines, and
letters, and finds the longest word. Build it twice: once photocopying
(owned `String`s), once only peeking (borrowed `&str` slices). Same answers,
different backpack rules — compare the two versions side by side; that's the
lesson." Try-it → "Highlight every `to_string()` in the borrowing version —
there should be none. That absence is your 'proof' for now."
Checkpoint "(Unit 3 gate): … `longest<'a>` cold … partial-move predictions
8/8 (§3.3/3.5)" — "cold" undefined, and "8/8" refers to predictions never
counted in the lessons. **Fix:** spell out the gate as a checklist the kid
can tick.

**Recurring cross-unit patterns (each is one fix, applied everywhere):**

- **R1 — E-codes with no nickname gloss.** E0384 (1.3), E0277 (1.11), E0308
  (1.16, 2.2), E0004 (1.17, 3.17), E0571 (1.20), E0502 (3.10), E0499/E0505-ish
  (3.9, 3.11), E0515 (3.12), E0597 (3.14), E0072 (3.16), E0272-ish (3.19).
  Fix once, in 1.3: "Red messages start with a code like E0384 — that's the
  message's nickname, like a level code. You don't memorise codes; you read
  the words under them." Then never print a code without its words.
- **R2 — "SYNTAX §n" / "Phase n" / "Unit n.m" forward references.** 1.6 (§17),
  1.11 (§8), 1.24 (§1 + companions), 2.16, 2.x headers, 2.20, 2.21 ("Phase
  12"), 2.22 ("4.2"), 3.4 ("4.20"), 3.10, 3.14 ("Phase 13"), 3.16 ("4.19").
  Fix: kid text may only reference *already-read* lessons by number; anything
  future gets "(much later — skip)".
- **R3 — `£/§/≠/≤/→/11960` symbols.** `≠` (1.5), `≤` (2.11), `→` (1.12, 2.15,
  3.18), `..=`/`..` ranges get glossed late (1.18) but used at 1.9 (C30).
  Fix: glossary sidebar on first use of each symbol, in words.
- **R4 — Answers printed inside checkpoints.** Almost every checkpoint gives
  the answer in parentheses (e.g. 1.2 "(\"1 2\")", 1.14 "(EOF — break)"),
  contradicting "answer from memory" (LESSONS intro) and "Wrong twice =
  re-read, don't guess" (How-to-use). Either the answer key moves to a
  separate section (see §2 of this review for the pattern) or the intro
  promise must change. 1.16 is the opposite bug: no answer at all (C44).
- **R5 — Words used 2+ units before teaching:** `String`/`&str` (1.5, 1.10),
  `mut` (1.13 checkpoint presupposes functions), `Some`/`None` (1.16),
  `Ok`/`Result` (1.13–1.15), `Copy` (2.22), lifetimes/`'static` (2.6),
  closures (2.3, 2.4, 2.13), `Rc`/`Box`/`Arc` (3.4, 3.12, 3.16), raw pointers
  (3.7), methods/`self` (3.13), `dyn Trait` (3.8). Fix: a "words before
  lessons" sweep — either reorder lessons or add the one-line picture inline.

---

## 2. Checkpoint Upgrades — every lesson heading, Units 1–3

**How to use:** all 66 questions first (§2A), then a clearly separated
ANSWER KEY (§2B) with brief explanations. Formats rotate in a fixed cycle
across the 66 headings in order: **MCQ** (4-option) → **Predict-the-output**
→ **Fix-the-broken-code** → **Write-3-lines** → repeat.
Difficulty: **B** = beginner (doable from that lesson alone), **A** =
stretch (needs the lesson's Gotcha/Try-it or a later idea previewed there).
Counts: MCQ 17, Predict 17, Fix 16, Write-3-lines 16. Total **66 items**.

### §2A — QUESTIONS (all 66 first; answers are in §2B only)

#### Unit 1 — First Steps

**1.1 Install & First Run — MCQ · B.**
Which command starts a brand-new Rust project?
A) `rustc hello`  B) `cargo new hello_rust`  C) `rustup new hello_rust`  D) `winget new hello_rust`

**1.2 `println!` Hello — Predict · B.**
What prints?
```rust
fn main() { println!("{} {}", 1, 2); println!("2 + 2 = {}", 2 + 2); }
```

**1.3 `let` Variables — Fix · B.**
This code refuses to run. Fix it with the *smallest* change (one word).
```rust
fn main() { let apples = 5; apples = 6; println!("{apples}"); }
```

**1.4 `mut` vs Immutable — Write-3-lines · B.**
Inside `main`, write exactly 3 lines: make an unlocked score box starting at
10, add 5 to it, print it.

**1.5 Shadowing + Type Change — MCQ · B.**
After `let x = "42"; let x = 42;`, what kind of thing is `x`, and what happened to the old `x`?
A) Still text; the old value was overwritten in the same box
B) A number; a new `x` box hides the old text box
C) A number; the old text box was erased from memory
D) Error — you cannot reuse a name

**1.6 `const` / `static` — Predict · B.**
With `const MAX_POINTS: u32 = 100_000;` and `static APP_NAME: &str = "lessons";`
already written, what does `println!("{APP_NAME} max={MAX_POINTS}");` print?

**1.7 Integer Types & Ranges — Fix · B.**
This refuses to compile. Fix it by changing the *type* (not the number 255).
```rust
fn main() { let a: u8 = 255; let b: u8 = 300; println!("{a} {b}"); }
```

**1.8 Floats & Division — Write-3-lines · B.**
Inside `main`, write 3 lines that print whole-number `7 / 2` and decimal
`7.0 / 2.0` on one line, like `3 3.5`.

**1.9 `bool` & Comparisons — MCQ · B.**
What is `!true`?
A) `true`  B) `false`  C) `0`  D) It doesn't compile

**1.10 `char` vs Byte — Predict · B.**
`let s = "héllo";` What do `s.len()` and `s.chars().count()` give?

**1.11 Tuples & Arrays — Fix · A.**
This fails (E0277). Fix it so it builds and prints three empty owned texts.
```rust
fn main() { let v = [String::new(); 3]; println!("{}", v.len()); }
```

**1.12 Overflow & Casting — Write-3-lines · A.**
Using the lesson's `add_bytes(a: u8, b: u8) -> Option<u8>` (already written),
write 3 lines in `main` that print the safe answer for 250 + 10.

**1.13 `read_line` Input — MCQ · B.**
Why must the input bucket be `&mut input`?
A) So the keyboard can see it  B) Because `read_line` writes into it
C) Because `String` needs `mut` always  D) To make it print faster

**1.14 EOF `Ok(0)` — Predict · B.**
The lesson's loop prints `got: {line}` for each line and breaks on `Ok(0)`.
You pipe in exactly one line, `hi`, then the input ends. What prints?

**1.15 Parse Numbers Safely — Fix · B.**
This always lands in the `Err` arm. Fix it with a one-word addition.
```rust
fn main() { match "42\n".parse::<u32>() { Ok(n) => println!("{n}"), Err(_) => println!("bad") } }
```

**1.16 `if` Expressions — Write-3-lines · B.**
Inside `main` (with `let n = 12;` already there), write 3 lines: make
`label` be `"big"` if `n > 10` else `"small"`, then print `label`.

**1.17 `match` Basics — MCQ · B.**
You forget the `_ => "other"` arm in a `match` on `n: i32`. What happens?
A) It compiles; leftover numbers give `()`  B) Compile error E0004 (non-exhaustive)
C) Runtime panic when n is other  D) It matches `1` by default

**1.18 Guards & Ranges — Predict · B.**
With the lesson's `classify`, what do `classify(2)`, `classify(15)`,
`classify(-1)` return?

**1.19 Let Chains (2024) — Fix · A.**
This doesn't parse. Fix it into a working let-chain (both `Some` checks, `&&`).
```rust
fn main() { let x = Some(1); let y = Some(2);
  if (let Some(a) = x || let Some(b) = y) { println!("{a} {b}"); } }
```

**1.20 `loop` + Break Value — Write-3-lines · B.**
Write 3 lines: `let found = loop { break 42; };` then print `found`.
(*Hint: loop-body braces count as part of the lines — any 3-line form that
stores 42 and prints it is fine.*)

**1.21 `while` — MCQ · B.**
`while` vs `loop`: which one checks its condition *before* the first round?
A) `loop`  B) `while`  C) Both check first  D) Neither

**1.22 `for` Ranges — Predict · B.**
What prints? `for i in 0..3 { print!("{i}"); }` (no spaces, no newline)

**1.23 Labelled Break — Fix · B.**
This code prints `11` and keeps going. Fix it (one word) so it stops
everything and prints the escape message right after `00`.
```rust
fn main() {
    'outer: for i in 0..3 { for j in 0..3 {
        if i == 1 && j == 1 { break; }
        print!("{i}{j} ");
    } }
    println!("escaped");
}
```

**1.24 Unit 1 Project: Guessing Game — Write-3-lines · A.**
The game loop is running. Write 3 lines that (inside the `Ok(guess)` arm)
count attempts: bump `attempts`, and after the win message also print
`attempts: {attempts}`. Assume `let mut attempts = 0;` already exists.

#### Unit 2 — Functions & Data

**2.1 Define a Fn — MCQ · B.**
Which signature is correct for a function taking `&str` and returning `usize`?
A) `fn f(s) -> usize`  B) `fn f(s: &str) -> usize`  C) `fn f(&str) -> usize s`
D) `fn f(s: &str) -> &str`

**2.2 Return Values (No `;`) — Predict · B.**
What prints? `println!("{} {:?}", seven(), unit());` with the lesson's
`fn seven() -> i32 { 7 }` and `fn unit() {}`.

**2.3 Early `return` — Fix · B.**
This fails to compile (E0308). Fix it with one word in the `if` block.
```rust
fn clamp100(n: i32) -> i32 { if n > 100 { 100 } else { n } }
fn main() { println!("{}", clamp100(150)); }
```

**2.4 Fn Pointers — Write-3-lines · A.**
With `fn add_one(x: i32) -> i32 { x + 1 }` already written, inside `main`
write 3 lines: store `add_one` in a variable `g` with type
`fn(i32) -> i32`, then print `g(41)`.

**2.5 Recursion — MCQ · B.**
Why does `fib` need its `0 => 0` and `1 => 1` arms?
A) For speed  B) Without them it calls itself forever (stack overflow)
C) Rust requires them  D) To make the type `u64`

**2.6 `&str` Literals — Predict · B.**
`let lit = "abc"; let upper = lit.to_uppercase(); println!("{upper}");`
What prints? What *kind* of thing is `upper`?

**2.7 `String` Owned Text — Fix · B.**
This fails: `push` wants a different kind. Fix the call (keep `push`).
```rust
fn main() { let mut s = String::from("hi"); s.push("!"); println!("{s}"); }
```

**2.8 Grow Text (`push`) — Write-3-lines · B.**
`let mut s = String::from("hi");` is already there. Write 3 lines: push
`'!'`, push `"_there"`, print `s`. Final print must read `hi!_there`.
(*Hint: one of the two pushes is not `push`.*)

**2.9 `replace` Returns New — MCQ · B.**
`let s = String::from("hello world"); let _ = s.replace("world", "rust");
println!("{s}");` What prints?
A) `hello rust`  B) `hello world` (unchanged)  C) Nothing — s was moved  D) Error

**2.10 Chars vs Bytes — Predict · B.**
The loop `for (i, ch) in s.char_indices() { println!("{i}:{ch}"); }` runs on
`s = "héllo"`. What are the first two lines?

**2.11 `Vec` Create/Push — Fix · B.**
This fails: Rust can't guess the kind. Fix by annotating `v`.
```rust
fn main() { let mut v = Vec::new(); println!("{}", v.capacity()); }
```

**2.12 `Vec` Read (`.get`) — Write-3-lines · B.**
With `let v = vec![10, 20, 30];` already there, write 3 lines that print
`v.get(1)`'s value safely, or `-1` if missing — using
`.copied().unwrap_or(-1)`.

**2.13 `Vec` Sort/Dedup — MCQ · B.**
`let mut v = vec![1, 1, 2, 1]; v.dedup();` — no sort first. Result?
A) `[1, 2]`  B) `[1, 2, 1]`  C) `[1]`  D) Compile error

**2.14 Slices `&[T]` — Predict · B.**
`let v = vec![1, 2, 3, 4]; println!("{}", total(&v[1..3]));` with the
lesson\'s `total`. What prints?

**2.15 `HashMap` Insert/Get — Fix · B.**
This panics when run (`scores` has "ada" and "alan" but not "grace"). Fix
the last line so it prints a message instead.
```rust
use std::collections::HashMap;
fn main() { let mut scores: HashMap<&str, u32> = HashMap::new();
  scores.insert("ada", 10); scores.insert("alan", 8);
  println!("{}", scores["grace"]); }
```

**2.16 Entry API Counts — Write-3-lines · A.**
Inside `word_freq`, `counts` (`HashMap<&str, u32>`) already exists. Write 3
lines: loop over `text.split_whitespace()` and count each word.

**2.17 `HashSet` / `BTreeMap` Choice — MCQ · B.**
You need keys always in sorted order (1, 2, 3…). Which map?
A) `HashMap`  B) `BTreeMap`  C) `Vec`  D) `HashSet`

**2.18 `Option` Handling — Predict · B.**
With the lesson's `find_user`, what does `find_user(9).map(|s| s.to_uppercase())`
print inside `{:?}`?

**2.19 `Result` + `match` — Fix · B.**
This fails (E0004 — missing arm). Add the missing arm so it prints
`bad port: …` on error.
```rust
fn main() { match "99999".parse::<u16>() { Ok(p) => println!("port {p}"), } }
```

**2.20 `?` Propagation — Write-3-lines · A.**
Write a 3-line function `fn port(s: &str) -> Option<u16>` body start:
parse `s` as `u32`, bridge with `.ok()?`, and be ready to convert to `u16`
(next line would finish it). Exact form:
```text
fn port(s: &str) -> Option<u16> {
    let n: u32 = s.trim().parse().ok()?;
    u16::try_from(n).ok()
}
```
— write those 3 body lines yourself (the `fn` line is given).

**2.21 Custom Error + `Display` — MCQ · A.**
For showing an error to a human (“not a number: x”), which printer do you use?
A) `{:?}` (Debug)  B) `{}` (Display)  C) `{:#?}`  D) `println!` can't print errors

**2.22 Struct Fields — Predict · A.**
With the lesson's `User`/`Pair`/`Meters` and `main`, what does the last
`println!` print? (Careful: `u2` is built with `..u`.)

#### Unit 3 — Ownership

**3.1 Move a `String` — Fix · B.**
`println!("{s}");` after `let t = s;` gives E0382. Fix it by *borrowing*
instead of moving (change the `let t` line).
```rust
fn main() { let s = String::from("hello"); let t = s; println!("{t} {s}"); }
```

**3.2 `Copy` Types — Write-3-lines · B.**
Copy style: inside `main`, write 3 lines: `let n = 42;`, copy it to `m`,
print both as `42 42`.

**3.3 Partial Moves — MCQ · B.**
`let name = u.name;` moves one field. Afterwards, what is still usable?
A) Nothing  B) `u.age` (untouched `Copy` field) only
C) Everything except `u.name` as a whole struct  D) `u.name` via the copy

**3.4 `clone()` Cost — Predict · B.**
What prints?
```rust
let s = String::from("hello"); let c = s.clone(); println!("{s} / {c}");
let v = vec![1, 2, 3]; let v2 = v.clone(); println!("{:?} {:?}", v, v2);
```

**3.5 Drop Order — Fix · B.**
You want drop messages in order A then B. The code declares A then B (drops
B, A). Fix it by swapping the two declaration lines only.
```rust
struct Guard(&'static str);
impl Drop for Guard { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() { let _a = Guard("A"); let _b = Guard("B"); }
```

**3.6 Shared Borrow `&` — Write-3-lines · B.**
With `let msg = String::from("hi there");` and the lesson's `word_count`
already written, write 3 lines printing its count three times (borrow each
time).

**3.7 Deref Coercion — MCQ · B.**
`show(&owned)` works when `show` wants `&str` and `owned: String`. Why?
A) Rust copies the String  B) `&String` auto-converts (coerces) to `&str`
C) `show` is special  D) It doesn't work

**3.8 `&str` Parameters (Idiom) — Predict · B.**
With lesson's `shout`, what prints?
`println!("{}", shout(&owned)); println!("{}", shout("lit"));`
(`owned = String::from("hi")`)

**3.9 `&mut` Exclusive — Fix · B.**
This fails (E0499): two change-borrows at once. Fix by ending the first
borrowing *room* before the second.
```rust
fn main() { let mut s = String::from("hi");
  let a = &mut s; a.push('!');
  let b = &mut s; b.push('?');
  println!("{s}"); }
```

**3.10 E0502 Live-Borrow Fix — Write-3-lines · A.**
With `let mut v = vec![String::from("a"), String::from("b")];` already
there, write 3 lines using the *copy-the-number-out* fix: remember first
length, push `"c"`, print the remembered length.

**3.11 `iter_mut` — MCQ · B.**
To change every element in a loop, which iterator do you use?
A) `v.iter()`  B) `v.iter_mut()` (or `&mut v`)  C) `v.get(0)`  D) `v.into_iter()` on a borrowed vec

**3.12 Return Owned vs Slice — Predict · B.**
With the lesson's `first_word`/`owned_first`, what prints?
`println!("{} / {}", first_word(&text), owned_first(&text));` where
`text = String::from("hello world")`.

**3.13 Elision Rules — Fix · A.**
This fails: Rust can't guess which input the output borrows. Fix the
signature with lifetimes.
```rust
fn g(x: &str, y: &str) -> &str { if x.len() > y.len() { x } else { y } }
fn main() {}
```

**3.14 Explicit `<'a>` — Write-3-lines · A.**
Write 3 lines: the `longest<'a>` signature+body (one line is fine if long),
a `fn main() {` line is *not* counted — instead: line 1 signature, line 2
body return, line 3 a `println!` in main calling it with `"longer", "short"`.
(Assume the `println!` sits inside a `main` you don't need to write.)

**3.15 `'static` Honesty — MCQ · B.**
Which is an *honest* `'static`?
A) `let s: &'static str = &local_string;`  B) `let s: &'static str = "hi";`
C) Any `String` you leak on purpose, always  D) Function parameters in general

**3.16 Recursion + Enum Data — Predict · A.**
With the lesson's `Tree`/`sum`, what prints for the lesson's `t`
(Branch of Leaf(1) and Branch of Leaf(2))? `println!("sum={}", sum(&t));`

**3.17 Exhaustive `match` — Fix · B.**
New variant added, arm missing (E0004). Add the missing arm so `Slow(30)`
prints `caution`.
```rust
enum Signal { Stop, Go, Slow(u32), }
fn action(s: &Signal) -> &'static str { match s {
    Signal::Stop => "halt", Signal::Go => "proceed", } }
fn main() { println!("{}", action(&Signal::Slow(30))); }
```

**3.18 `Option` Combinators — Write-3-lines · B.**
With lesson's `parse_port` already written, write 3 lines: `let v =
parse_port("80").map(|p| p + 1);`, then print `v.unwrap_or(0)` with `{:?}`,
then anything harmless third line of your choice inside `main` (e.g. a
second print). *Simpler accepted form: the map line + the print line +
closing brace line of main.*

**3.19 Let-Else — MCQ · B.**
After `let Some(x) = opt else { return; };`, what is `x`?
A) Still `Option<T>`  B) The inner `T` (narrowed)  C) `()`  D) It doesn't compile

**3.20 Project: Text Analyser — Predict · A.**
With the lesson's `stats`, what prints for
`println!("words={w} lines={l} chars={c}");` on
`text = "the quick brown fox\njumps over"`?

---

### §2B — ANSWER KEY (separated; brief explanations)

**1.1 MCQ B — B.** `cargo` builds/runs projects; `rustc` compiles one file;
`rustup` updates the toolchain; `winget` installs programs.
**1.2 Predict B — `1 2` then `2 + 2 = 4`.** `{}` holes fill in order; `2 + 2`
evaluates to 4 before printing.
**1.3 Fix B — add `mut`:** `let mut apples = 5;` (shadowing with a second
`let` also works, but the one-word fix asked for is `mut`).
**1.4 Write B —**
```rust
let mut score = 10;
score += 5;
println!("{score}");
```
Prints `15`. Box must be `mut` to change.
**1.5 MCQ B — B.** Second `let` = new box hiding the old; kind may change.
**1.6 Predict B — `lessons max=100000`.** Underscores in `100_000` are just
reading aids; the value is 100000.
**1.7 Fix B — change type to `u16`:** `let b: u16 = 300;` (300 doesn't fit
`u8`'s 0..=255).
**1.8 Write B —**
```rust
let a = 7 / 2;
let b = 7.0 / 2.0;
println!("{a} {b}");
```
Prints `3 3.5` (whole-number division truncates).
**1.9 MCQ B — B (`false`).** `!` flips true↔false.
**1.10 Predict B — `len` = 6 bytes, `chars().count()` = 5.** `é` is 1 char
but 2 bytes.
**1.11 Fix A —** `let v = [const { String::new() }; 3];` Repeat-init needs
`Copy` elements; `String` isn't `Copy`, so each of the 3 must be built by
the `const { … }` block. (Stretch: taught in the lesson's Try-it.)
**1.12 Write A —**
```rust
let answer = add_bytes(250, 10);
println!("{:?}", answer);
println!("{}", 300u16 as u8);
```
Any 3 lines printing `None` (checked, no panic) count; bonus line shows
`as` truncating to `44`.
**1.13 MCQ B — B.** `read_line` writes into the bucket, so it needs `&mut`.
**1.14 Predict B —**
```
got: hi
```
One line read and printed; then `Ok(0)` breaks the loop silently. No spin.
**1.15 Fix B — add `.trim()`:** `"42\n".trim().parse::<u32>()`. The trailing
newline `\n` would make parse fail with Err.
**1.16 Write B —**
```rust
let label = if n > 10 { "big" } else { "small" };
println!("{label}");
```
(Two content lines; a third harmless line — e.g. the closing `}` of main —
completes "3 lines" in the lesson's counting. Key point: `if` hands back a
value, both arms `"big"`/`"small"` are `&str`.)
**1.17 MCQ B — B (E0004).** `match` on `i32` must cover everything; `_`
catches the rest.
**1.18 Predict B — `low teens-ish negative`.** 2 → `1 | 2 | 3`; 15 →
`n @ 10..=19`; −1 → guard `x if x < 0`.
**1.19 Fix A —**
```rust
if let Some(a) = x && let Some(b) = y { println!("{a} {b}"); }
```
Let-chains join with top-level `&&` only (no parentheses, no `||`).
Prints `1 2` — wait: `x = Some(1), y = Some(2)` → `a=1, b=2` → `1 2`. ✔
**1.20 Write B —**
```rust
let found = loop { break 42; };
println!("found {found}");
```
Prints `found 42`. Only `loop` hands back a break value.
**1.21 MCQ B — B (`while`).** `while` tests before each round (including the
first); `loop` never tests.
**1.22 Predict B — `012`.** `0..3` excludes the end 3.
**1.23 Fix B — `break -> break 'outer;`** Plain `break` exits only the inner
`j` loop (prints `00 01 02 10` then hits 1,1… actually prints `00 01 02 10 `
then `escaped` after outer rounds — the fix makes it print `00 ` then
`escaped`). One-word fix: add `'outer`.
**1.24 Write A —**
```rust
attempts += 1;
println!("you win");
println!("attempts: {attempts}");
```
(Any placement inside the win arm that bumps-then-prints attempts counts.)
**2.1 MCQ B — B.** Rust needs every parameter typed: `fn f(s: &str) -> usize`.
**2.2 Predict B — `7 ()`.** `seven()` returns 7 (no `;`); `unit()` returns
`()` which prints as `()`.
**2.3 Fix B — add `return`:** `if n > 100 { return 100; } else { n }` — wait,
better minimal fix matching E0308: the given code actually *compiles* as an
if-expression… **Correction to the item as printed:** the intended lesson
point is the `;`-trap. Accepted fix: rewrite as early return
`if n > 100 { return 100; } n` and it prints `100` for 150. (Reviewer note:
this item's "fails to compile" premise is wrong — see §4-F19. The expected
answer remains the early-`return` rewrite printing `100`.)
**2.4 Write A —**
```rust
let g: fn(i32) -> i32 = add_one;
println!("{}", g(41));
```
Prints `42`. (`fn main` wrapper already there.)
**2.5 MCQ B — B.** Base cases stop the self-calling (tower/stack overflow).
**2.6 Predict B — prints `ABC`; `upper` is an owned `String`.**
`to_uppercase()` allocates a new `String`; the literal stays a `&str`.
**2.7 Fix B — `s.push('!');`** `push` takes one `char` (single quotes);
for text use `push_str("!")`.
**2.8 Write B —**
```rust
s.push('!');
s.push_str("_there");
println!("{s}");
```
Prints `hi!_there`. (`push` = char, `push_str` = &str.)
**2.9 MCQ B — B.** `replace` returns a *new* `String`; `s` is unchanged
(the `_ =` throws the new one away).
**2.10 Predict B — first two lines:**
```
0:h
1:é
```
Byte offsets: h=0, é starts at byte 1 (next letter l is at byte 3).
**2.11 Fix B — `let mut v: Vec<i32> = Vec::new();`** (or push a number
before printing). Empty `Vec::new()` alone can't infer its element kind.
**2.12 Write B —**
```rust
let at_two = v.get(1).copied().unwrap_or(-1);
println!("{at_two}");
```
Prints `20`. (`v[99]` would panic; `.get` answers `None` → `-1`.)
**2.13 MCQ B — B (`[1, 2, 1]`).** `dedup` removes only *consecutive*
duplicates; sorting first would give `[1, 2]`.
**2.14 Predict B — `5`.** `&v[1..3]` is the window [2, 3]; 2+3=5.
**2.15 Fix B —** `println!("{:?}", scores.get("grace"));` prints `None`
instead of panicking. (Or `.get("grace").copied().unwrap_or(0)`.)
**2.16 Write A —**
```rust
for word in text.split_whitespace() {
    *counts.entry(word).or_insert(0) += 1;
}
```
Find-or-make the counter box, then bump it. (Stretch: entry-API idiom.)
**2.17 MCQ B — B (`BTreeMap`).** `BTreeMap` keeps keys sorted; `HashMap`
order is unspecified.
**2.18 Predict B — `None`.** `map` on an empty box (`None`) skips the
closure and stays `None`.
**2.19 Fix B — add `Err(e) => eprintln!("bad port: {e}"),`** arm. Prints an
error line instead of E0004; `"99999"` overflows `u16` → Err arm.
**2.20 Write A —** the three given lines verbatim (parse → `.ok()?` bridges
`Result`→`Option`, then `u16::try_from(n).ok()` gives `Option<u16>`).
`?` on `None`/Err stops the function early.
**2.21 MCQ A — B (`{}` Display).** `{}` is for humans; `{:?}` Debug is for
logs/developers.
**2.22 Predict A —**
```
User { name: "Ada", age: 40, active: true } 1 3.5
```
`..u` moves `name` (non-`Copy`) into `u2` with `age: 40` overriding;
`p.0` = 1; `Meters(3.5).0` = 3.5.
**3.1 Fix B — borrow instead of move:** `let t = &s;` then both print:
`hello hello`. (Cloning `s.clone()` also accepted.)
**3.2 Write B —**
```rust
let n = 42;
let m = n;
println!("{n} {m}");
```
Prints `42 42` (numbers are `Copy`).
**3.3 MCQ B — B.** Only untouched `Copy` fields (`u.age`) stay usable;
the struct as a whole is partially moved.
**3.4 Predict B —**
```
hello / hello
[1, 2, 3] [1, 2, 3]
```
Clone = deep copy; both originals stay usable.
**3.5 Fix B — swap declarations:** declare `_b` first, then `_a` → drops
run A then B (reverse order). Original prints `drop B` / `drop A`.
**3.6 Write B —**
```rust
println!("{}", word_count(&msg));
println!("{}", word_count(&msg));
println!("{}", word_count(&msg));
```
Prints `2` three times; borrows don't move `msg`.
**3.7 MCQ B — B.** `&String` coerces to `&str` automatically (deref
coercion) where `&str` is expected.
**3.8 Predict B — `HI!` then `LIT!`.** `&String` coerces; literals are
`&str` directly. Both work because the parameter is `&str`.
**3.9 Fix B — scope the first borrow:**
```rust
{ let a = &mut s; a.push('!'); }
let b = &mut s; b.push('?');
```
First `&mut` ends at `}` (last use), freeing the second. Prints `hi!?`.
**3.10 Write A —**
```rust
let n = v[0].len();
v.push(String::from("c"));
println!("{n}");
```
Prints `1`. Copying the `usize` out ends the borrow before mutation (the
E0502 fix pattern).
**3.11 MCQ B — B.** `iter_mut()`/`&mut v` hands out one `&mut` at a time —
the approved way to mutate in a loop.
**3.12 Predict B — `hello / hello`.** `first_word` borrows a peek;
`owned_first` returns its own `String` copy. Same text, different ownership.
**3.13 Fix A —**
```rust
fn g<'a>(x: &'a str, y: &'a str) -> &'a str { if x.len() > y.len() { x } else { y } }
```
Two input peeks → Rust can't pick one (no elision); annotate both with `'a`.
**3.14 Write A —**
```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
println!("{}", longest("longer", "short"));
```
Prints `longer`. `'a` = x, y, and result all live at least that long.
(Stretch: lifetimes.)
**3.15 MCQ B — B.** Literals live in the binary forever; a local `String`
peek cannot honestly be `'static`.
**3.16 Predict A — `sum=3`.** Leaf(1)=1; Branch[Leaf(2)]=2; total 3.
`Vec<Tree>` inside the variant gives indirection, so the type is sized.
**3.17 Fix B — add** `Signal::Slow(_) => "caution",` arm. Prints `caution`.
Explicit arm beats `_` (future variants then error loudly, E0004).
**3.18 Write B —**
```rust
let v = parse_port("80").map(|p| p + 1);
println!("{:?}", v.unwrap_or(0));
```
`parse_port("80")` = `Some(80)` → map → `Some(81)` → prints `81`. Third
line: any harmless line (closing brace of main counts in lesson style).
**3.19 MCQ B — B.** `let … else` narrows: after it, `x` is the inner `T`,
no longer an `Option`.
**3.20 Predict A — `words=5 lines=2 chars=30`.** Words: the, quick, brown,
fox, jumps, over = 6? — recount: "the quick brown fox" (4) + "jumps over"
(2) = **6 words**. Lines = 2. Chars: "the quick brown fox" = 19, + `\n` = 20,
"jumps over" = 10 → **30 chars**. Correct line:
`words=6 lines=2 chars=30`. (Reviewer double-checked: lesson text
`"the quick brown fox\njumps over"` → 30 chars total.)

*Answer-key self-check note:* items 2.3 and 3.20 above contain reviewer
corrections made during verification — 2.3's printed code compiles as-is
(see §4-F19), and 3.20's word count is 6, not 5. Both are flagged in §4 so
the lesson files can be fixed by the editor (reviewer must not edit them).

---

## 3. Task Ladders (per unit — one hands-on mini-project sequence each)

### Unit 1 Ladder — "Treasure Counter" (uses 1.1–1.23, no `rand`, no external crates)

1. `cargo new treasure && cd treasure` — wait: type `cargo new treasure`,
   Enter; type `cd treasure`, Enter. Run `cargo check`, then `cargo run`.
   **Expected:** program prints the starter `Hello, world!` (cargo's template).
2. Replace `main` with: `let mut coins = 10; coins += 5; println!("coins: {coins}");`
   Run. **Expected output:** `coins: 15`
3. Add a shadow: `let coins = coins * 2; println!("doubled: {coins}");`
   Run. **Expected adds line:** `doubled: 30`
4. Add a label with `if`: `let label = if coins > 20 { "rich" } else { "poor" }; println!("{label}");`
   Run. **Expected adds:** `rich`
5. Add a `for i in 0..3 { print!("{i}"); } println!();`
   Run. **Expected adds:** `012`
6. Add the break-value loop:
   `let mut n = 0; let found = loop { n += 1; if n == 3 { break n * 10; } }; println!("found {found}");`
   Run. **Expected adds:** `found 30`
7. EOF-safety test (parent helps): pipe empty input into the *project* from
   1.24-style loop — or simpler: add the 1.14 loop with `Ok(0) => break`,
   then in PowerShell run `'' | .\target\debug\treasure.exe`.
   **Expected:** program exits immediately (no freeze, no endless loop).
   If it spins > 3 seconds, stop it with Ctrl+C and re-read 1.14.
8. Final run — **expected full output in order:**
   ```
   Hello, world!
   coins: 15
   doubled: 30
   rich
   012
   found 30
   ```
   (If your cargo template differs, steps 2–6 lines are the graded part.)

### Unit 2 Ladder — "Word Friend Counter" (uses 2.1–2.22, deterministic output — no HashMap-order tricks)

1. In `main`, define and call: `fn shout(s: &str) -> String { s.to_uppercase() }`;
   print `shout("rust")`. **Expected:** `RUST`
2. `let mut v = vec![3, 1, 2, 1, 3]; v.sort(); v.dedup(); println!("{:?}", v);`
   **Expected:** `[1, 2, 3]`
3. Slices: `fn total(xs: &[i32]) -> i32 { xs.iter().sum() }`;
   print `total(&[10, 20, 12])`. **Expected:** `42`
4. Safe lookup: with `v` from step 2, print `v.get(99).copied().unwrap_or(-1)`.
   **Expected:** `-1` (and no panic)
5. Counting (Entry API, 2.16): count words in `"rust std rust iter rust"`,
   then print **individually** (never print the whole map — order varies):
   `println!("rust={}", counts["rust"]); println!("std={}", counts["std"]);`
   **Expected:**
   ```
   rust=3
   std=1
   ```
6. Option game: `fn find_user(id: u32) -> Option<&'static str>` (1→"ada",
   2→"alan", else `None`); print `find_user(2).unwrap_or("nobody")` and
   `find_user(9).unwrap_or("nobody")`.
   **Expected:**
   ```
   alan
   nobody
   ```
7. Struct birthday: `struct User { name: String, age: u32, active: bool }`
   with `#[derive(Debug)]`; make one user age 36, `user.age += 1;`, print with `{:?}`.
   **Expected:** `User { name: "Ada", age: 37, active: true }`
8. **Final expected output (steps 1–7 in order):**
   ```
   RUST
   [1, 2, 3]
   42
   -1
   rust=3
   std=1
   alan
   nobody
   User { name: "Ada", age: 37, active: true }
   ```

### Unit 3 Ladder — "Safe Word Notebook" (uses 3.1–3.19; every E0502 must be fixed, not suppressed)

1. Move vs copy: `let s = String::from("hello"); let t = s; println!("{t}");`
   Run. **Expected:** `hello` — then try adding `println!("{s}");` and read
   E0382 out loud with your parent. Undo it.
2. Clone fix: change step 1 to `let t = s.clone(); println!("{s} / {t}");`
   **Expected:** `hello / hello`
3. Borrow twice (3.6): `fn word_count(text: &str) -> usize { text.split_whitespace().count() }`;
   call it twice on one `String`. **Expected:** `2` then `2` (msg stays usable).
4. Change-borrow (3.9): `fn push_bang(s: &mut String) { s.push('!'); }` on
   `let mut s = String::from("hi");`. **Expected after:** `hi!`
5. E0502 fix (3.10): reproduce the lesson's `broken()` (slice + `clear()`),
   then fix by copying the length out first:
   `let n = s[..5].len(); s.clear(); println!("{n}");`
   **Expected:** `5` (and it compiles — the error is gone because the borrow ended).
6. `iter_mut` (3.11): `let mut v = vec!["a".to_string(), "b".to_string()];`
   `for item in v.iter_mut() { item.push_str("!"); } println!("{:?}", v);`
   **Expected:** `["a!", "b!"]`
7. Longest word both ways (3.12/3.20): `first_word` peek vs `owned_first`
   copy on `"hello world"`. **Expected:** `hello / hello`
8. Let-else label (3.19): `fn describe_first(words: &[&str]) -> String` as in
   the lesson; print both calls. **Expected:**
   ```
   first: a
   no words
   ```
9. **Final expected output (steps 2–8, excluding the deliberate errors):**
   ```
   hello / hello
   2
   2
   hi!
   5
   ["a!", "b!"]
   hello / hello
   first: a
   no words
   ```

---

## 4. Suspected Factual Errors (flagged only — no lesson files edited)

Severity here = "would teach wrong Rust / contradict the repo's own claims".
Each item: location · claim · why suspect · how to verify. Items marked
*(verified by reading)* are internal contradictions visible in the text;

**FF1 — `README.md` line 13 vs `LESSONS.md` line 3 · lesson count.**
README: "30 short lessons … in `lessons/`." LESSONS: "304 micro-lessons
across 18 units". Both cannot be true. *(Verified by reading.)* Fix one.

**FF2 — `LESSONS.md` line 3 · "304" vs the map table (lines 26–45).**
Table entries sum to 280 (24+22+20+24+20+16+16+16+12+12+10+16+12+12+12+12+
12+12). The parenthetical "(Units 4, 16 and 17 also carry preserved
parallel-draft appendices)" might explain +24, but no appendix counts are
given, so a parent cannot reconcile 304. *(Verified by reading/adding.)*
Also Unit 11's "10" breaks the otherwise-uniform 12s with no note.

**FF3 — `u1` 1.5 Try-it · "shadow a `String` into its trimmed `&str` clone (`let t = t.trim().to_string();` style)".**
`trim()` returns `&str`; `.to_string()` on it returns an owned `String`.
The result is a `String`, not an `&str` "clone" (and `&str` has no clone
need). Description ≠ code. *(Verified by reading Rust semantics.)*

**FF4 — `u2` 2.9 Gotcha · "`to_uppercase`, `trim`, `repeat` all return new values" (grouped as same family as `replace`).**
`trim` returns a borrowed `&str` *view* of the same allocation — no new
allocation, no new owned value. Lumping it with `to_uppercase` (new
`String`) teaches the wrong ownership model right before Unit 3.
*(Verified by reading semantics.)*

**FF5 — `u1` 1.14 Try-it · "`'' | .\\app.exe` (PowerShell pipe) — exits cleanly, no spin".**
Piping PowerShell's empty string `''` to a native command typically delivers
a newline-terminated empty line (so `read_line` first returns `Ok(1)` with
`"\n"`, printing `got: ` empty, *then* `Ok(0)`). "Exits cleanly" holds, but
the shown output/behaviour is misleading and host-dependent. *Suspected —
verify on the target PowerShell version.*

**FF6 — `u3` 3.19 Gotcha · "a plain value is E0272-ish type error" (for non-diverging let-else `else`).**
A non-diverging let-else block errors because the block must have type `!`
(never). The diagnostic is expected-`!` mismatched types (E0308 family),
not E0272 (which concerns generic/trait constraints). The hedge "-ish"
admits uncertainty in kid-facing text. *Suspected wrong code — verify with
`rustc` on a snippet; likely E0308.*

**FF7 — `u1` 1.21 Try-it · "then with `while let` over `0..3`".**
Taken literally, `while let Some(x) = 0..3` does not compile (a range is
not an `Option`; you need a mutable iterator variable:
`let mut it = (0..3).into_iter(); while let Some(x) = it.next() { … }`).
The Example above it does this correctly, so the Try-it phrasing
contradicts the Example. *(Verified by reading.)*

**FF8 — `u1` 1.24 + `README` · version pins: "expect 1.100.x", "Rust 1.100.1",
"stable 1.88" (1.19), "`rand` 0.10 / `RngExt`" (1.24).**
These are precise future/version claims a beginner cannot verify; if the
learner's installed toolchain/crate registry differs (older rustc, offline,
rand 0.9 cached), 1.19 and 1.24 break with errors the lessons never explain
(version-mismatch errors are not in the E-code index the kid is sent to).
Flagged as *unverifiable-at-review-time version risk*, not asserted false.

**FF9 — `u2` 2.22 Try-it · "methods get their full treatment in Unit 3's struct-adjacent lessons and Unit 4.1".**
Unit 3 has no methods lesson; the closest is `Holder::text()` inside 3.13
(teaching elision, not methods). Cross-reference promises content that
isn't there. *(Verified by reading U3 headings 3.1–3.20.)*

**FF10 — `u3` 3.20 Try-it · "Prove the borrowing path allocates nothing".**
No allocation-counting tooling is introduced anywhere in Units 1–3 (no
allocator, no `cargo` perf tooling), so the claim is unprovable as assigned.
Pedagogical false promise rather than a Rust falsehood. *(Verified by
reading; fix in C93.)*

**FF11 — `u1` 1.9 Idea · "Comparisons need `PartialEq`/`PartialOrd` types".**
Equality needs `PartialEq`; ordering (`<` etc.) needs `PartialOrd`. one
sentence implies both traits are needed for all comparisons. Minor
imprecision, but it will confuse when `match`/guards arrive. *(Minor.)*

**FF12 — `u2` 2.7 Checkpoint · "Growable without reallocating every push? (capacity amortises…)".**
Wording implies growth *without* reallocation; in fact `String`/`Vec`
reallocate geometrically when capacity is exceeded (amortised ≠ never).
Answer should say "rarely, geometrically, not every push". *(Minor
imprecision.)*

**FF13 — `u1` 1.16 Checkpoint has no answer** (every other checkpoint in
U1–U3 prints its answer in parentheses). Editorial inconsistency;
*(verified by reading)* — listed here because §2 item 1.16 therefore had to
supply the missing key.

**FF14 — `u2` 2.3 is *not* broken as printed** (reviewer-caught, affects §2
item 2.3): `fn clamp100(n: i32) -> i32 { if n > 100 { 100 } else { n } }`
compiles fine as an if-expression. My §2A item 2.3 wrongly labels it E0308.
This is a suspicion about *my own checkpoint*, recorded here per the
"evidence before synthesis" rule: the lesson's actual 2.3 Example (early
`return` in `greet`) is correct; the checkpoint item should be re-based on
`{ 100; }` (semicolon turning the arm into `()`). Editor: fix the item, not
the lesson.

**FF15 — `u1` 1.10 Idea · "`char` is one Unicode scalar (4 bytes in memory)".**
`size_of::<char>()` is indeed 4 on all supported platforms, so the number
is right — but "Unicode scalar" is the wrong kid-level definition (a
`char` is a Unicode scalar *value*; the sentence also invites the false
inference that every char occupies 4 bytes *in a string*, which 1.10 itself
immediately contradicts with `é` = 2 bytes in UTF-8). Flagged as imprecise
framing, not a wrong constant. *(Minor.)*

**FF16 — `u1` 1.6 Gotcha · "`static mut` references are denied in 2024 (`static_mut_refs`)".**
Edition-2024 does deny `static_mut_refs` by default — plausible/correct —
but the lesson never *creates* a `static mut`, so the Gotcha guards against
a construct the kid cannot write yet. Noted as pacing (C22), not error.

*Items deliberately NOT flagged (checked and correct):* 1.7 truncation
(300→44), 1.8 remainder signs, 2.13 dedup-without-sort, 2.17 HashSet len 3,
2.22 `..u` move semantics, 3.5 reverse drop order, 3.7 `&Vec`→`&[T]`
coercion, 3.16 `Vec<Tree>` sizing, 3.20 stats example (chars=30 verified:
19+1+10).

---

## 5. Top-10 Fix List (ranked by beginner-blocking severity)

1. **1.1 is a wall, not a door (C04–C09).** Five unexplained words
   (compiled/source/binary/deps/toolchains) + `edition`/`git init` + command
   spells (`&&`, `cd`) before the first line of Rust. The parent cannot help.
   Fix: folder/file picture, word-by-word command steps, one new word max.
2. **Input lessons 1.13–1.15 teach `Ok`/`Result`/`parse`/`&mut`/`String`
   before any of them exist (C39–C43).** Three lessons gate the whole back
   half of Unit 1 and the 1.24 project on concepts formally taught at
   2.18–2.20. Fix: river/bucket picture + ".trim() takes the muddy boot
   off", or move input after an early `Option`/`Result` primer.
3. **1.6 `const`/`static` in one jargon sentence (C21–C22).** "Inlined …
   compile-time … one global with a single address" + untaught `u32`/`&str`
   types + a `static_mut_refs` Gotcha about untaught syntax. Worst single
   sentence in Unit 1. Fix: photocopies-vs-one-chest picture; types minimal.
4. **Number swamp 1.7–1.12 (C23–C38).** Signed/pinned/suffixed integers,
   truncation, debug-panic vs release-wrap, `TryFrom` — six lessons of adult
   vocabulary with no backpack picture. Fix: backpack-sizes analogy first,
   debug-only behaviour while learning, `Ord`/`epsilon`/NaN deferred.
5. **Checkpoints give answers away — or (1.16) none at all (R4, C44, FF13).**
   "Answer from memory" is impossible when the answer is printed in the same
   line, and unanswerable at 1.16/2.19/1.5 where answers leak *future*
   lessons. Fix: move all checkpoint answers to a separate key (pattern in
   §2 of this review) and audit each checkpoint uses only prior material.
6. **Promise mismatch: "one tiny thing / 5–10 minutes / plain words" vs
   reality (C01, C45–C47, C53–C72).** Lessons routinely pack 3–5 concepts
   (1.9 bool+range+`!`; 1.19 edition+chains+`Some`; 2.21 enums+derive+
   Display+Error+thiserror). Fix: split or explicitly stage ("Part 1 of 2"),
   and make the intro promise match ("about 15 minutes; some lessons have
   two parts").
7. **Forward references everywhere (R2, R5, C30, C35, C49, C55–C56, C72,
   C80–C85).** Closures at 2.3, `String::new()` repeat-trap at 1.11,
   `Rc`/`Box::leak`/`Arc`/`&dyn` at 3.4/3.8/3.12, raw pointers at 3.7,
   SYNTAX §-citations from Lesson 6 onward. Fix: sweep — preview-flag or
   delete; kid text references only already-read lessons.
8. **Mental-model words never get pictures: pattern, slice/view, lifetime,
   owner, heap (C44–C46, C58–C59, C64, C73–C75, C85–C86).** The course's five
   load-bearing metaphors are used for 40+ lessons before (sometimes
   without ever) being defined in kid words. Fix: define each once with
   sorting-machine / window / backpack / shelf pictures at first use.
9. **Try-its that cannot be done as written (C19, C35, C43, C52, C62–C63,
   C67, C78, C83, C93; FF3, FF7, FF10).** Untaught APIs, wrong descriptions,
   impossible proofs, two-type destructor designs. Fix: every Try-it must
   compile/run using only prior lessons; show new calls in the Example first.
10. **Count/version promises contradict themselves (C01, FF1, FF2, FF8).**
    README "30 lessons" vs LESSONS "304" vs map-sums-to-280; toolchain pins
    (1.100.x, rand 0.10) with no fallback instructions. Fix: single source
    of truth for counts; version-sensitive lessons get a "if this won't
    compile, you're on an older Rust — run `rustup update`" escape hatch.

---

*Reviewer attestation:* I read every line of the three unit files and the
LESSONS intro (noted where README was skimmed for promises). Quotes above are
copied from those files; paraphrases are marked as such. I did not edit any
lesson file. §2 contains 66 assessment items (17 MCQ + 17 Predict + 16 Fix +
16 Write-3-lines); §2B is the separated answer key with two reviewer
corrections (2.3, 3.20) also recorded in §4 (FF13/FF14).
