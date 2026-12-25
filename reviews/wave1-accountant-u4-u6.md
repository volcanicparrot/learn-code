# Wave 1 Review — Accountant Persona, Units 4–6

Reviewer persona: 29-year-old former accountant, zero programming background,
career-switching into tech, studying ~1 hour/day after work, anxious about
looking stupid, needs crystal-clear "why should I care" framing, allergic to
unexplained jargon.

Files read completely:

- `rust/lessons/u4-abstraction.md` (micro-lessons 4.1–4.24 **plus** the
  preserved appendix "Lesson 4.1"–"Lesson 4.6")
- `rust/lessons/u5-real-programs.md` (5.1–5.20)
- `rust/lessons/u6-advanced-language.md` (6.1–6.16)

`rust/LESSONS.md` skimmed for the promises made to this learner. Heading
inventory assessed below: 24 (U4 micro) + 6 (U4 appendix) + 20 (U5) + 16 (U6)
= **66 lesson headings**.

Promises this persona is holding the course to (from `rust/LESSONS.md`):

> "Each lesson teaches that one thing **in plain words**, shows a real
> example, gives you a `Try it` task, warns you about the classic trap, and
> ends with a checkpoint you can answer from memory. Lessons are short on
> purpose — one concept, ~5–10 minutes."

> "Read the **Idea** (what + why, in plain English)."

Unit promises in the map table:

- Unit 4: "design reusable, testable code"
- Unit 5: "ship a tested, documented CLI"
- Unit 6: "read/write advanced signatures with stated invariants"

Verdict in one line: the code examples are mostly kind and concrete, but the
*prose* repeatedly spends jargon it never earns, the payoff projects arrive
very late (4.24 shapes, 5.20 wordcount, nothing in U6), and several lessons
ask a 1-hour/day learner to swallow 4–6 new terms at once. That is the quit
risk — not difficulty per se, but feeling stupid in private.

---

## 1. Jargon / confusion log

Format: file · heading · exact term/phrase quoted · problem
(never defined / defined late / defined circularly) · suggested plain-English
definition in accountant terms, or where to move an earlier definition.
Ledger analogies are deliberate: this persona thinks in ledgers, balances,
invoices, audits and filing cabinets.

### Unit 4 — `u4-abstraction.md` (micro-lessons)

| # | Heading | Exact term (quoted) | Problem | Suggested plain definition / move earlier |
|---|---|---|---|---|
| J1 | 4.1 `mod` + Files | "loads `name.rs`" ; "module tree mirrors an outline" ; "E0583 file-not-found" | "module tree" and error codes used before any plain picture; "loads" hides that the *compiler* reads the file | First sentence fix: "Think of your program as a filing cabinet. A `mod name;` line says: 'the `name` folder's papers are part of this cabinet — go read `name.rs`.' The tree is just the cabinet → drawer → folder layout." Put this analogy *before* the syntax. |
| J2 | 4.2 `pub` / Visibility | "Fields private + methods = invariants hold (2.22)" | "invariants" never defined in U4; outsourced to "(2.22)" with no gloss. This learner will not flip back | Define inline: "An **invariant** is a rule that must always stay true — like 'an account balance is never negative.' Private fields + public methods = nobody can break the rule behind your back; they must use the counter window (the methods) where you check." Move the "(2.22)" pointer to a footnote, not the definition. |
| J3 | 4.2 | "Ladder: `< pub(super) < pub(crate) < pub`" | Ladder notation assumes `<` means "narrower than"; `pub(super)`/`pub(crate)` never translated | "From tightest to loosest door: only this drawer (`pub(super)` = only the parent drawer) → whole office (`pub(crate)` = everyone in this project) → street (`pub` = anyone who downloads your project)." |
| J4 | 4.2 | "`pub` on a field freezes your representation for every downstream crate" | "representation", "downstream crate" both undefined | Representation = "what the inside of your invoice form looks like (which boxes, in what order)." Downstream = "projects other people build *using* yours." Translation: "If you make a field public, you can never redesign that form — everyone else's paperwork depends on its exact boxes." |
| J5 | 4.2 example | "`audit_tag`, `crate-visible only`" | "crate" itself undefined anywhere in 4.1–4.2 | Define once in 4.1: "A **crate** is one whole project package — one `lib.rs` or one `main.rs` plus everything it pulls in. Like one client file: one cover, many pages." Then reuse. |
| J6 | 4.3 Paths & `use` | "`use a::{b, c};` groups; `as` aliases; `pub use` re-exports shape your public API" | "aliases", "re-exports", "public API" compressed into one breath | Alias = "nickname, like calling the 'Accounts Receivable Ledger' just 'AR' to save typing." Re-export = "putting a signpost on the office door so visitors find the drawer without knowing the corridor." API = "the counter window other people are allowed to use." |
| J7 | 4.4 Lib vs Bin Crates | "Workspace = many crates, one lockfile" | Workspace and lockfile both undefined here (lockfile isn't explained until 5.17!) | Move-earlier fix: one line — "A **lockfile** (`Cargo.lock`) is a frozen price list: the exact version of every outside library your project used when it last worked." Workspace = "several client files sharing one office filing cabinet (and one frozen price list)." |
| J8 | 4.4 | "thin binary (args, printing, exits)" | "binary", "args" undefined | Binary = "the finished program you can double-click/run, like an `.exe`." Args = "words typed after the program name, like `wordcount invoice.txt`." Thin = "the bin crate does almost nothing itself — it just hands the work to the library and prints the answer, like a receptionist." |
| J9 | 4.5 Define a Trait | "declares behavior" ; "Orphan rule: trait *or* type must be yours" | "orphan" is a metaphor with no story; "behavior" vague | Orphan rule story: "You may only staple a new instruction sheet (*impl*) onto a form if either the instruction sheet or the form was printed by your office. You can't add pages to another firm's official form — they'd clash with theirs." Trait = "a job description: 'anything with an `area()` method can be totalled up in the shapes column.'" |
| J10 | 4.6 Default Methods | "Supertraits (`trait Sub: Super`) require the parent too" ; checkpoint-unrelated "no body" | "supertrait" defined only by the colon syntax | "A supertrait is a prerequisite qualification: to be hired as a `Sub` you must first hold the `Super` licence. The compiler checks you hold both." |
| J11 | 4.7 Bounds `T: Trait` | "Multiple bounds: `T: A + B`, or a `where` clause" ; "overly tight bounds reject valid callers" | "bound"/"caller" undefined | Bound = "an entry requirement printed on the form: 'only shapes that can be measured (implement `Display`) may enter this function.'" Caller = "the code that hands something in." |
| J12 | 4.8 `impl Trait` Args | "anonymous generic param (static dispatch, no turbofish needed)" | Three undefined terms in one parenthesis; "turbofish" appears **only** here and in 4.12's Try-it, never explained | Dispatch plain: "`fn f(x: impl Display)` means 'any type that can be printed — the compiler stamps a copy of this function for each type you actually use.'" Turbofish move earlier (gloss at first use in 2.x or 4.8): "`first::<i32>(…)` — the `::<i32>` is like writing the currency on an invoice blank ('this one is in pounds'); Rust calls that spelling a 'turbofish'." |
| J13 | 4.9 RPIT + `use<'a>` | "hides a concrete type" ; "captures *all* in-scope lifetimes by default" ; "Type/const params always captured" | The hardest sentence in U4 lands in lesson 9 with zero analogy and `lifetime` itself only skimmed in U3 | Capture = "the returned package quietly carries a copy of (or a reference to) some of the things lying on the desk when it was made." Lifetime = "how long a borrowed paper stays valid before it must be shredded." RPIT = "the function promises 'you'll get something iterable' without naming the exact brand — like promising 'a stapler' without saying which model is in the box." Mark this lesson A-stretch (see §3). |
| J14 | 4.10 `dyn` + Object Safety | "`dyn Trait` = trait object (fat pointer + vtable, dynamic dispatch)" ; "Object-safe traits only: no generic methods, no `Self`-returning methods, no associated consts" ; "`Self: Sized` methods allowed but off-vtable" | "fat pointer", "vtable", "dynamic dispatch", "object safety", "Sized" — five undefined terms in the Idea; the checkpoint then asks "compile-time vs runtime dispatch? *(monomorphised vs vtable)*" using two more undefined words. Classic circular checkpoint | Picture first, terms second: "A `dyn Area` value is an unlabelled envelope plus an instruction card taped to it ('if asked for `area()`, do *this*'). The envelope is the fat part (data + card pointer); the card index is the **vtable**. **Dispatch** = which instruction card gets followed. **Object-safe** = 'the instruction card can be written without knowing the exact type in advance.'" |
| J15 | 4.11 Upcasting `dyn` | "`&dyn Sub` → `&dyn Super` directly (stable)" ; Gotcha "downcasting needs `Any` + `downcast_ref`" | "upcast/downcast" never given the physical picture; "Any" unexplained | Upcast = "filing a specialised form (invoice) under the general heading (paperwork): always allowed, you just see less detail." Downcast = "trying to guess which specialised form is inside a folder marked only 'paperwork' — the office makes you ask specially (`Any`) and check (returns maybe-nothing)." |
| J16 | 4.12 Generics `<T>` | "the compiler **monomorphises** (one concrete copy per used type — zero-cost, compile-time/size cost)" | "monomorphise" and "zero-cost" dropped without analogy; "compile-time/size cost" is accountant-hostile jargon | "Monomorphise = the word processor prints a separate filled-in copy of your blank invoice template for pounds, and another for euros. Runtime (when the program runs) is fast/free because the copy is pre-made; you pay instead while printing (compile time) and in thicker paper stacks (binary size)." |
| J17 | 4.13 Associated Types | "`type Output;` … = one chosen type per impl (vs a parameter many)" ; checkpoint "cardinality?" | "cardinality" is maths-department vocabulary this persona has never met; "per impl" assumes "impl" is a noun everyone knows | "An **associated type** is a blank on the form that *each office fills in once, permanently*: Celsius calculators always output a number (`f64`) — never a word. A type *parameter* is a blank the *customer* fills in per visit. One fixed answer vs chosen per call." Replace "cardinality" with "who chooses, and how often?" |
| J18 | 4.14 Derive Macros | "`#[derive(Debug, Clone, PartialEq)]` generates trait impls" ; "proc macros in general are Phase 13 reading" | "derive"/"proc macro"/"Phase 13" all opaque; learner told to defer without a reason to care | "A derive is autocopy: you tick boxes (`Debug`, `Clone`) and Rust's photocopier writes the boring boilerplate implementations for you instead of you typing them." Proc macro one-liner: "a program that writes code for the compiler itself — you only *use* other people's (`#[derive]`, `#[test]`); writing one is library-author work (Unit 7+)." |
| J19 | 4.15 Closures Capture | "capture by ref/mut/move — the compiler picks `Fn`/`FnMut`/`FnOnce` from how the body uses captures" | "capture" metaphor (a net? a photo?) never cashed out | Capture = "a sticky note the little function carries with it: it can peek at nearby variables (by ref), scribble on them (by mut), or take the original sheet into its pocket (move — the desk no longer has it)." |
| J20 | 4.17 Iterator Adapters | "adapters are **lazy** — nothing runs until a consumer pulls: `map`, `filter`, …" | "adapter", "lazy", "consumer", "pulls" are four metaphors stacked, none anchored | Spreadsheet picture (perfect for this persona): "`map`/`filter` are formulas typed into a column — they compute *nothing* until someone presses recalculate or reads the total. The **consumer** (`collect`, `sum`, `for`) is the person who actually reads the column and forces the sums to happen." |
| J21 | 4.18 Consumers | "`collect::<Vec<_>>()` needs the type stated or inferred from annotation (E0282 otherwise)" | "inferred", "annotation" undefined; E0282 is a stranger | "Inferred = the compiler guesses from context, like you guessing a currency from other entries on the invoice. Annotation = you writing the currency in yourself so it doesn't have to guess: `let total: Vec<i32> = …`." |
| J22 | 4.19 `Box<T>` Recursion | "`Box<T>` = heap indirection" ; "recursive types need it … or E0072" ; "`Box<dyn Trait>` owns trait objects" | "heap", "indirection", "recursive type", "owns" undefined | Heap/stack picture: "Most values live on your desk (the stack) where sizes must be known upfront. A `Box` puts the bulky filing box in the storeroom (the **heap**) and leaves a claim ticket on the desk. **Recursive** = a folder that contains a smaller folder that contains…" (linked list). "Indirection = instead of the thing itself, a ticket pointing at where the thing is stored." |
| J23 | 4.20 `Rc` / `Arc` + `Weak` | "shared ownership: `Rc` (single-thread, counter bump on clone), `Arc` (atomic counter, multi-thread)" ; Gotcha "`Rc` is `!Send` — across threads use `Arc` (and `Arc<T>` Send iff T Send+Sync; `Arc<RefCell<_>>` is NOT Send)" | "atomic", "thread", "Send/Sync" all undefined *here*; threads don't appear until 5.1. The `!` notation is never explained | Counter picture: "every time someone takes a photocopy of the shared ledger and passes it round, a tally mark is added; when the last copy is shredded, the original is finally filed away." Atomic = "the tally is updated in one uninterruptible step, so two people tallying at once can't both read '5' and both write '6'." `!Send` translated: "the `!` means 'not allowed': this type may **not** be *sent* to another worker thread." |
| J24 | 4.21 `RefCell` / `Cell` | "interior mutability trades compile-time checks for runtime ones" ; "`RefCell` is `Send` iff T: Send; `!Sync`; guards `!Send`" | "interior mutability" is pure jargon; three `Send/Sync` claims before 5.3 defined them | "Interior mutability = changing the contents of a box while only holding its outside label — like amending a ledger entry through the envelope window. `RefCell` is the version with an alarm: it *allows* it but screams (panics) if two people hold conflicting pencils at once." Move the Send/Sync line to 5.3 or gloss: "see 5.3 for Send/Sync; short version: `RefCell` can be *sent* to another thread but not *shared simultaneously*." |
| J25 | 4.22 `Cow` Clone-on-Write | "`Cow<'a, B>` = borrowed-or-owned. Parse/transform paths that *might* allocate stay zero-cost on the clean path" ; checkpoint "one branch — zero alloc" | "allocate/alloc", "zero-cost", "clean path" undefined; checkpoint answer is the definition restated (circular) | Allocate = "spending money to photocopy a page / rent storeroom space for a new `String`." Cow = "use the customer's original invoice if it's already correct; only pay for a photocopy when you must write on it. 'Clean path' = the happy case where the document was already fine and you spent £0." |
| J26 | 4.23 `Pin` Futures Preview | "`Pin<Box<dyn Future>>` pins a future so it can't move after first poll (self-referential state machines)" | This is the single most opaque Idea in U4: pin, poll, future, self-referential, state machine — five undefined terms, and futures aren't taught until 5.8 | Either move 4.23 after 5.9, or replace with: "Preview only — futures get their real lesson in 5.8. For now: a future is a recipe that isn't cooked until asked; `Pin` is tape that stops the recipe card being moved once cooking has started, because the recipe may refer to its own ingredients by name ('add the sauce from step 2')." Add "(you don't need this yet — Unit 5)" to lower anxiety. |
| J27 | 4.24 Project | "`parse("circle 2.5") -> Result<Box<dyn Area>, String>`" ; "print a table sorted by area descending (`sort_by` + `total_cmp`)" | `total_cmp`, `sort_by`, "descending" assumed; `Result` errors-as-values only from U2 | One-line gloss at first use: "`total_cmp` compares floats safely (needed because `NaN` breaks normal `<`); 'descending' = biggest first, like largest balance at the top of the report." |
| J28 | Appendix 4.1 | "A **crate** is the unit of compilation" ; "the syntax you'd type in a multi-file crate is in the block marked FRAG after it" | "unit of compilation", "FRAG" unexplained to a beginner (FRAG is course-internal tooling vocabulary) | "Unit of compilation = the chunk the compiler processes in one go — one project package." FRAG gloss at first appendix appearance: "`FRAG` blocks are diagrams of multi-file layouts; they don't run as one block — the comment above each part tells you which file it belongs in." |
| J29 | Appendix 4.2 | "that's the whole loop" ; "left off the vtable (callable only on concrete types)" | "loop" means the define→impl cycle, not a programming loop — genuinely ambiguous for a novice | "that's the whole cycle: write the job description once, then tick the box for each type that qualifies." |
| J30 | Appendix 4.3 | "which you can only build by returning one concrete type (closures from 4.4 are the classic trick)" | Misleading restriction (see §4) and "classic trick" unexplained | "…which you build by returning one specific type and simply not naming it — an iterator adapter chain, a closure, or your own wrapper struct are the usual ways." |
| J31 | Appendix 4.5 | "`Rc` is not thread-safe (`!Send`/`!Sync`)" ; "two `Rc`s pointing at each other never hit a count of zero and leak" | "leak" undefined; "thread-safe" is the jargon the lesson was supposed to replace | Leak = "the copies never all get shredded, so the storeroom box sits there forever using space — a memory leak." Thread-safe = "safe when several workers handle the same ledger at the same time." |

### Unit 5 — `u5-real-programs.md`

| # | Heading | Exact term (quoted) | Problem | Suggested plain definition / move earlier |
|---|---|---|---|---|
| J32 | 5.1 `thread::spawn` / `join` | "runs a closure on a new OS thread; `join()` waits and returns its result" ; "Spawned threads need **owned** (`'static`) data" | "thread", "OS", "'static" undefined at first use in the unit that needs them most | Thread = "an extra worker at the desk who works at the same time as you." OS = "the operating system (Windows) — each thread is a real worker the OS schedules." Owned/`'static` = "the worker must bring their own photocopies (data owned by the closure), because borrowed papers might be shredded by the main desk before the worker finishes reading them." |
| J33 | 5.2 Scoped Threads | "borrows freely and auto-joins — no `'static` required, no `Arc` ceremony for read-only sharing" | "ceremony" is a joke that lands only if you already know `Arc`; "auto-joins" undefined | "Auto-join = the scope waits at the door and collects every worker before letting you leave the room — so borrowed papers are guaranteed still alive. `Arc` ceremony = the clone-the-shared-box paperwork from 4.20." |
| J34 | 5.3 `Send` / `Sync` Rules | "`Send` = safe to move between threads; `Sync` = safe to share `&T` between threads" | Actually one of the better definitions — but "`&T`", "auto-derived", "`Rc` is `!Send`" still assume notation fluency; and this definition arrives *after* 4.20/4.21 already spent `Send/Sync` | Cross-reference fix at 4.20/4.21: "(`Send`/`Sync` get their full lesson at 5.3 — short version: can this be handed to another worker / shared by several at once?)". Accountant picture: "Send = the ledger can be couriered to another office. Sync = several offices can read the same ledger simultaneously without anyone writing over anyone else." |
| J35 | 5.4 `mpsc` Channels | "multiple producers (`Sender` clones), one consumer" ; "Sized variant: `sync_channel(n)` (bounded/backpressure)" | "bounded", "backpressure" undefined; `mpsc` never expanded | mpsc = "multiple producers, single consumer — like several tellers feeding one queue." Bounded = "the queue has a fixed number of slots; when full, tellers must wait." Backpressure = "the pressure of a full queue pushing back on the tellers so they slow down instead of burying the desk in paper." |
| J36 | 5.5 `Arc<Mutex>` Counter | "clone the `Arc` per thread, `lock()` guard derefs to `T`" ; "Poisoned lock (panic while held) → `expect("lock poisoned")`" ; Try-it: "simulate the logic race single-threaded instead" | "guard", "deref", "poisoned", "race" all undefined; the Try-it asks for a simulation it never describes | Mutex = "a bathroom lock on the ledger cabinet: one person inside amending entries, everyone else queues." Guard = "the key token you hold while inside — drop it and the next person enters." Poisoned = "the person inside fainted (panicked) mid-entry: the numbers may be half-written, so the lock is marked 'do not trust until audited'." Race = "two workers read 'balance 100', both add 10, both write '110' — one update is lost (the classic lost-update bug accountants know from shared spreadsheets)." |
| J37 | 5.6 `RwLock` + Poisoning | "`RwLock` = many readers XOR one writer" ; GC: "every later lock returns `Err(PoisonError)` holding the (possibly inconsistent) guard" ; Try-it "writer starvation note" | "XOR", "contend", "starvation", "inconsistent" undefined | XOR in words: "many readers at once **or** one writer — never both." Reading-room picture: "any number of people may read the ledger at the big table; to write, everyone must leave and one editor works alone." Starvation = "new readers keep arriving and the waiting writer never gets a turn — like a queue-jumper problem at the counter." Contend = "fight over the same resource." |
| J38 | 5.7 Atomics & Orderings | "**Idea:** `AtomicBool`/`AtomicUsize`… lock-free counters/flags. Orderings: `Relaxed` (no sync), `Acquire`/`Release` (one-way sync), `AcqRel`, `SeqCst` (strongest, default-safe)" ; Gotcha "no happens-before guarantees" | "lock-free", "sync", "happens-before" undefined; the four orderings are defined by synonyms of each other (circular) | Turnstile picture: "an atomic counter is a turnstile clicker — two people passing through at once can never lose a click, and there's no lock/queue at all (that's 'lock-free'). **Ordering** = how strictly the clicker synchronises with events before/after it. Happens-before = 'event A definitely finished before event B started, for everyone.' Default advice stays: use `SeqCst` ('strongest') until you can explain a weaker one in one sentence." |
| J39 | 5.8 Futures Are Lazy | "`async fn`/blocks are **state machines**: nothing runs until polled" ; "Dropping a future mid-flight = cancellation (its captures drop)" | "state machine", "polled", "mid-flight", "captures drop" undefined | Recipe picture: "an `async` block is a recipe written down but not cooked. The **executor** (cook, 5.9) keeps asking 'done yet?' — that's **polling**. A 'state machine' is just the recipe's bookmark: 'I'm at step 3, waiting for the oven.'" Cancellation = "tearing up the recipe mid-cook: ingredients (captures) get thrown away." |
| J40 | 5.9 Executors (Tokio) | "**std has no executor and no `block_on`**" ; "You pick a runtime: `#[tokio::main]`, `Runtime::block_on`, or `futures::executor::block_on` (tiny tests)" ; "pin `reqwest@0.12`" | "executor", "runtime", "pin (a version)" undefined; version numbers arrive with no reason to care | Executor = "the cook who keeps polling recipes (5.8)." Runtime = "the hired kitchen + cook (Tokio) you bring in because Rust ships recipes but no kitchen." `#[tokio::main]` = "a sticker on `main` saying 'hire the Tokio kitchen before running this.'" Pin = "write the exact recipe version ('reqwest 0.12, no substitutes') in the shopping list so next month's shop doesn't hand you a different flavour." |
| J41 | 5.10 `select!` / `join!` | "`tokio::select!` runs the first finisher and drops the rest (biased; ordering + cancellation safety)" ; "scope guards so drops are safe (5.11)" | "biased", "cancellation safety", "scope guards" all undefined; "(biased)" is actively misleading without the keyword (see §4) | `join!` = "wait for both deliveries." `select!` = "take whichever delivery arrives first and refuse the rest ('timed out' vs 'slow branch' in the example is exactly a postal race)." Cancellation-safe = "safe to abandon halfway: no half-written invoice left behind when the future is dropped." Biased = "only matters if you write the literal word `biased` — then branches are checked top-to-bottom in your written order; without it, Tokio picks fairly among ready branches." |
| J42 | 5.11 `MutexGuard` Across Await | "`std::sync::MutexGuard` is `!Send`: holding it across `.await` makes the future `!Send` → `tokio::spawn` rejects at compile time" | Assumes 5.8–5.10 fluency; "local futures", "executor thread pool" vocabulary | Bathroom-lock tie-in: "copy the number off the whiteboard, drop the key (guard), *then* wait for your phone call (`.await`). Holding the key while waiting locks the bathroom for everyone, including the cook who needs to do other work — so Tokio refuses to spawn such a future." |
| J43 | 5.12 `#[test]` + `cargo test` | "`cargo test` runs unit + integration + doc tests. `println!` is captured" | "unit/integration/doc tests" listed but not distinguished; "captured" undefined | Three test flavours in office terms: "unit test = check one calculator function alone; integration test = check the whole office works together using only the public counter window; doc test = check the examples printed in the instruction manual still give the right answers." Captured = "test output is swept into a bin and hidden unless you ask to see it (`-- --nocapture`) — like exam scribbles not shown to the class." |
| J44 | 5.14 Print-Debugging + Backtraces | "Panics: `RUST_BACKTRACE=1` … prints frames" ; "Breakpoints/step in VS Code via CodeLLDB" | "frames", "breakpoint", "CodeLLDB" (a tool name!) undefined | Backtrace = "the trail of 'who called whom' steps leading to the crash — like tracing an audit query back through who-initialled-what." Frames = "one step of that trail." Breakpoint = "a bookmark where the program pauses so you can inspect the ledger mid-calculation." CodeLLDB = "the name of the pausing/inspecting tool in VS Code (you don't type it — VS Code uses it behind the scenes)." |
| J45 | 5.15 Clippy / Fmt | "`cargo clippy` lints (CI: `-- -D warnings`)" ; "Run both from day one; never silence warnings you haven't read" | "lint", "CI" undefined — yet this persona is told to use them "from day one" | Lint = "the spell-checker that flags suspicious phrasing, not just typos." CI = "continuous integration — an automatic checker that runs every time code is uploaded, like an automated audit that must pass before anything is filed." |
| J46 | 5.16 `Cargo.toml` Profiles / Features | "`lto`, `codegen-units`, `opt-level`, `strip`" ; "versions are semver reqs (`"1"` = ≥1.0.0 <2.0.0)" | Four build knobs listed with zero effect explained; "semver" undefined | Semver = "version numbering with a promise: major.minor.patch; `"1"` means 'any 1.x update is fine, but a 2.0 (breaking changes) needs my explicit OK' — like agreeing to accept revised price lists within the same contract." Knobs in one line each: "`opt-level = 3` = polish the program hard before shipping; `lto` = let the optimiser see across files (slower to build, faster to run); `strip = true` = remove the debug name tags to shrink the file." |
| J47 | 5.17 Lockfiles & Versions | "reproducible builds, `--locked` in CI" ; "`cargo audit`/`cargo deny` check vulnerabilities/licences" | "reproducible", "vulnerabilities" undefined for this persona | Reproducible = "building again next month from the same frozen price list (`Cargo.lock`) gives the identical program — no surprise substitutions." Vulnerabilities = "known security holes in an ingredient library, like a recalled part in a supplier catalogue." |
| J48 | 5.18 docs.rs Publishing | "publishing = metadata (license!, description, repo, keywords) + `cargo login` + token + `cargo package` (what ships) + dry-run + `cargo publish`" ; "yank (not delete) bad versions" ; "`#![warn(missing_docs)]`" | "metadata", "token", "dry-run", "yank", crate-level `#![…]` all undefined | Publishing = "putting your calculator in the public catalogue (crates.io) for strangers to download." Token = "a secret password for uploading; never commit it to the repo, like never writing the safe combination on the office whiteboard." Dry-run = "a rehearsal packing of the box to check what's inside before posting it." Yank = "mark a bad version 'withdrawn — do not use' (strangers are warned off) without pretending it never existed." |
| J49 | 5.19 Workspace Layout | "`[workspace] members = ["crates/*"]` — many crates, one `Cargo.lock`, shared deps" ; "resolver = "2"" | "members/resolver" TOML explained only by example; note 5.16 says edition 2024 but workspace example pins resolver 2 (see §4) | Workspace = "one office with several client files (crates) sharing one filing cabinet and one frozen price list." Member = "one client file in the cabinet." |
| J50 | 5.20 Final Project | "hand-rolled arg parsing, match-first file reading, typed errors" ; "EOF-safe" ; "Then upgrade path: `clap` + `anyhow`/`thiserror`" | "typed errors", "EOF-safe", and the three upgrade crates all undefined *in the lesson that is supposed to be the payoff* | Typed errors = "errors with named causes (Usage vs Io) instead of one vague 'something failed' — like invoice queries stamped 'address missing' vs 'payment bounced'." EOF-safe = "doesn't crash when the file ends sooner than expected — the classic U1 lesson." `clap`/`anyhow`/`thiserror` = "ready-made libraries for command-line parsing and error handling (Unit 7 covers them; for 5.20 hand-roll first so you know what they replace)." |

### Unit 6 — `u6-advanced-language.md`

Unit 6's banner warns: "This unit is the deep end of the language itself —
the parts tutorials skip and code reviews assume." For this persona that
sentence reads as "brace yourself to feel stupid." Every term below is a
place that warning comes true.

| # | Heading | Exact term (quoted) | Problem | Suggested plain definition / move earlier |
|---|---|---|---|---|
| J51 | 6.1 Lifetime Bounds | "`T: 'a` means "T contains no references shorter than `'a`"" ; checkpoint "T outlives 'a — no refs inside T die before 'a" | "outlives" undefined; the Idea and the checkpoint define each other (circular) | "Outlives = 'is still alive after'. `T: 'a` = 'every borrowed slip of paper *inside* T stays valid at least as long as period `'a` — nobody shreds a receipt that the folder is still pointing at.'" |
| J52 | 6.2 Higher-Ranked Trait Bounds | "`for<'a> Fn(&'a str) -> &'a str` — "for *every* lifetime"" ; "Use it when elision would fix one lifetime and the signature needs *any*" | "elision" never defined in this unit (U3 term); the Try-it's plain-`Fn` version is never shown failing | Elision = "the compiler filling in the lifetime blanks for you automatically (U3) — fine until you need 'whichever lifetime the caller brings, every time.'" HRTB = "a standing order: 'this works for *any* validity period the caller hands me, not just the one stamp I expected.'" |
| J53 | 6.3 GATs | "associated types can themselves be generic: `type Item<'a> where Self: 'a;` (stable 1.65). This is how lending iterators work" | "GAT" acronym expanded only in the heading; "lending iterator" is a term of art with no story | Lending picture: "a normal iterator hands over a photocopy you keep; a *lending* iterator hands you the original sheet to read *while standing at the desk* — you must finish reading before asking for the next one, because the desk reclaims it." GAT = "an associated blank (J17) that also has its own validity-period stamp (`<'a>`), because the lent sheet's validity depends on the current loan." |
| J54 | 6.4 Sealed & Extension Traits | "sealed = private supertrait nobody outside your crate can impl" ; "Extension trait = your trait adding methods to foreign types (orphan-rule workaround)" | "sealed", "foreign" undefined; the Try-it error ("read the orphan/sealed error") requires knowing both | Sealed = "the membership list is closed: only forms printed in your office can carry the 'approved' stamp, because the stamp-strip itself is kept in a locked drawer (`mod sealed`) that outsiders can't reach." Extension trait = "your own instruction sheet that says 'any `str` may also do `shout()`' — legal because the instruction sheet is yours (J9)." |
| J55 | 6.5 `macro_rules!` Basics | "declarative macros match token patterns: `$e:expr`, `$t:ty`, `$i:ident`, `$p:pat`, `$( … )*` repetition" ; "2024: missing fragment specifier = hard error" ; checkpoint "$e:expr vs $e:tt? *(expr = fully parsed expression; tt = one token tree)*" | "token", "token tree", "fragment specifier", "hygiene" (Gotcha) undefined; "tt" never expanded at point of use | Token = "one word/piece of punctuation in your code, like one word on an invoice." Token tree (`tt`) = "a single word *or* a whole bracketed group treated as one lump — safest when the macro isn't sure what shape is coming." Fragment specifier = "the label after `$e:` saying what kind of piece you expect (`expr` = a complete calculation; `ty` = a type name; `ident` = a name). In 2024 edition the label is compulsory." Hygiene = "names invented inside the macro can't accidentally collide with your names outside it — the macro's scribbles stay in its own margin." |
| J56 | 6.6 Proc Macros (Concept) | "derive/attribute/function-like macros run at compile time via syn/quote/proc-macro2" ; "read "in this macro invocation"" | Cargo-cult crate names (syn/quote/proc-macro2) with no consumer payoff; no runnable example (the block is all comments) | One-liner each: "syn/quote/proc-macro2 are the standard toolbox *authors* of macros use; as a learner you only consume macros (`#[derive]`, `#[tokio::main]`, `#[test]`). `cargo expand` shows you the finished paperwork a macro generated — like asking the photocopier to show its work." |
| J57 | 6.7 `const fn` & Const Generics | "**Idea:** `const fn` runs at compile time (or runtime — same code). Const params: `struct Buf<const N: usize>` — size in the type" ; Gotcha "can't allocate (`Vec::new` is const since 1.83-ish — check your version) or do IO" | "compile time vs runtime" distinction assumed; "size in the type" is circular; the Gotcha contradicts itself (see §4) | Compile time = "while the program is being built/printed, before it ever runs." `Buf<3>` = "the form itself is printed for exactly 3 boxes — a 4-box form is a *different form*, not the same form filled differently." Allocation reminder from J25. |
| J58 | 6.8 `#[cfg]` & Features | "`#[cfg(feature = "x")]`, `#[cfg(debug_assertions)]`, `#[cfg(test)]` gate items" ; "`cfg!` is a runtime-bool macro evaluating to `true`/`false` at compile time — dead branches still type-check" | "gate" metaphor unexplained; the `cfg!` sentence says "runtime-bool" and "at compile time" in one breath (confusing, see §4) | Gate = "a switch that decides whether a function is even *included* when the program is built — switched-off code isn't compiled at all." `cfg!` = "a yes/no question answered at build time and frozen as the literal `true`/`false` in your code; the branch still exists when the program runs, it just always takes the same side." |
| J59 | 6.9 Async fn in Traits (AFIT) | "traits may declare `async fn` (stable 1.75). The returned future is opaque `impl Future` — **not dyn-compatible**" | "opaque", "dyn-compatible" undefined; example never actually runs a fetch (see §4) | Opaque = "labelled only 'a future comes back' — you may await it but cannot name its exact type." Dyn-compatible = "usable behind the envelope-and-instruction-card trick from 4.10. AFIT isn't, because every impl's future is a different unnameable type." |
| J60 | 6.10 The `Future` Trait & `poll` | "`Future::poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<T>`. The executor polls; `Waker` (via `cx.waker()`) re-schedules" | Signature-first presentation; `Waker`, "re-schedules" undefined; Try-it needs a crate the lesson doesn't set up | "The cook (executor) asks 'done yet?' (`poll`). Answers: `Ready(v)` = 'done, here's the value'; `Pending` = 'not yet — I'll ring the bell (`Waker`) when something changes; ask me again then.' Re-schedule = 'put me back in the queue when rung.'" |
| J61 | 6.11 `Stream` | "there is **no stable std `Stream` trait yet** (1.100)" ; "`StreamExt::next` needs `Sized` futures — trait objects need boxing (`BoxStream`)" | "Sized", "boxing" undefined; the "(1.100)" version claim is unverifiable as written (see §4) | Sized = "the compiler knows the exact size of the value — true of ordinary values, false of `dyn` envelopes (whose contents vary)." Boxing = "putting it in the `Box` storeroom (J22) so the size becomes fixed." Stream = "an iterator that waits (async) between items — like a file feed that drips invoices in as they arrive instead of having the whole pile upfront." |
| J62 | 6.12 The Five Unsafe Operations | "safe Rust excludes exactly five things, each requiring `unsafe`: (1) dereference raw pointer, (2) call unsafe fn/method, (3) access/modify `static mut`, (4) implement an unsafe trait, (5) access a `union` field" ; "Creating a raw pointer and *defining* an `unsafe fn` are safe themselves" | "raw pointer", "static mut", "union" undefined; "dereference" is Latinate | Raw pointer = "a bare address written on a slip of paper ('box 14, shelf 3') with no guarantee anything is actually there." Dereference = "actually opening that box and taking what's inside." `static mut` = "a single shared ledger page on the wall that anyone can scribble on (mutable + global)." Union = "a box designed to hold one of several types in the same space — you must be certain which." |
| J63 | 6.13 Raw Pointers & `unsafe extern` | "FFI declarations live in `unsafe extern` blocks (2024)" ; "`env::set_var` became `unsafe fn` in 2024 — global-state mutation is op #2 territory" | "FFI" acronym never expanded in this lesson | FFI = "Foreign Function Interface: calling functions written in other languages (C) — like phoning another firm's office and trusting their operator." |
| J64 | 6.14 `MaybeUninit` & `ManuallyDrop` | "`MaybeUninit<T>` = uninitialized memory you may init in place (`write`, then `assume_init`)" ; "`ManuallyDrop<T>` suppresses the drop (for FFI ownership handoffs)" ; checkpoint "MaybeUninit = raw, no tag byte; Option tracks validity in the type" | "memory", "init in place", "drop", "tag byte", "FFI" undefined; checkpoint's "in the type" is wrong-ish (see §4) | MaybeUninit = "a labelled empty box: you may put something in (`write`) and later *promise* 'it's filled now' (`assume_init`) — if you promise falsely, the program may read garbage and misbehave unpredictably (**UB** = undefined behaviour)." Drop = "the automatic shredding/disposal when a value's owner goes away." ManuallyDrop = "a box marked 'do NOT shred on disposal — ownership has been handed to the other firm.'" Tag byte = "the extra tick-box `Option` carries saying 'present/absent'." |
| J65 | 6.15 `static mut` (2024 Rules) | "references to `static mut` are deny-by-default errors (`static_mut_refs`)" ; "or `OnceLock`/`LazyLock` for init-once data" ; "synchronisation" | "`OnceLock`/`LazyLock`", "synchronisation", "deny-by-default" undefined; for this persona `OnceLock` looks like the *normal* tool and `static mut` the nightmare — the lesson's order may frighten unnecessarily | OnceLock = "a wall ledger that may be written *once* (first visitor fills it in; everyone after just reads) — safe without `unsafe`." LazyLock = "same, but the first entry is computed only when first needed." Synchronisation = "making sure two writers don't scribble simultaneously." |
| J66 | 6.16 Advanced Traits Checklist | "design decisions you can now make deliberately: static vs dynamic dispatch, sealed public traits, extension traits, associated types, GATs, HRTBs, AFIT. No new syntax: the deliverable is judgement" ; gate "(a) `for<'a>` HRTB signature, (b) GAT trait sketch, (c) `kv!`-style `macro_rules!`…" | The gate re-tests five acronyms with no worked "judgement" example decided and explained; "deliverable is judgement" will read as "so there's nothing to build?" | Add one worked decision narrative: "You are reviewing a colleague's invoice-summariser. The shape list comes from user uploads (types unknown at build time) → that's `dyn` (4.10), not generics. The output type differs per calculator → associated type (4.13). Sketch the signatures *for that app*." Judgement = "choosing which tool, and being able to say why in one sentence." |

Cross-cutting log notes:

- **"crate" is the worst offender**: used from 4.2 onward, defined (as "unit of
  compilation") only in the appendix at 4.1 *after* the micro-lessons. Fix in
  4.1 Idea, sentence one. (J5/J28)
- **"Send/Sync" are spent in 4.20–4.21 before being defined in 5.3.** Either
  gloss at first use (preferred) or move 5.3's definitions forward. (J23/J24/J34)
- **Error codes (E0583, E0277, E0072…)** are used as if the code itself were an
  explanation. Each first use gets a bracketed plain-English clause:
  "(E0072 = 'this type would need infinite size')". The codes are useful for
  looking things up later; they are not teaching.
- **Checkpoints that restate the Idea in the same jargon** (4.10 "monomorphised
  vs vtable", 4.22 "zero alloc", 6.1 "outlives") cannot catch misunderstanding —
  §2 replaces them.

---

## 2. Checkpoint upgrades

### 2.0 How to read this section

One new assessment item per lesson heading (66 items), rotating four formats:
**MCQ** (4-option multiple choice), **Predict** (predict-the-output),
**Fix** (fix-the-broken-code), **Write-3** (write ~3 lines). Difficulty:
**B** = Basic (can be answered from the lesson's Idea + example alone; the
1-hour/day learner should get these right tired), **A** = Advanced/stretch
(transfer or edge case; fine to miss on first pass — flagged so a wrong answer
doesn't read as "I'm stupid"). Questions come first (§2.1); the answer key
with explanations is separate (§2.2), per the brief. Accountant analogies are
used where they genuinely help this persona.

### 2.1 Questions

**Unit 4 — Abstraction**

1. **4.1 `mod` + Files — MCQ [B].** Which two spellings both declare a module?
   A. `mod shapes;` and `mod shapes { … }`
   B. `use shapes;` and `mod shapes;`
   C. `include shapes;` and `pub shapes;`
   D. `folder shapes;` and `file shapes;`

2. **4.2 `pub` / Visibility — Fix [B].** This fails to compile. Fix it with the
   smallest change that keeps `cents` private but lets `main` read the balance.
   ```rust
   mod bank { pub struct Account { cents: i64 } }
   fn main() { let a = bank::Account { cents: 500 }; println!("{}", a.cents); }
   ```

3. **4.3 Paths & `use` — Predict [B].** After `use std::io::{self, Read};`, which
   of these compile?
   A. `io::Error` only
   B. `Read` only
   C. both `io::Error` and `Read`
   D. neither

4. **4.4 Lib vs Bin Crates — MCQ [B].** A test file in `tests/check.rs` needs to
   call your library function `greeting`. How does it get it?
   A. `use crate::greeting;`
   B. `use super::greeting;`
   C. by the crate/lib name, e.g. `use demo::greeting;`
   D. it cannot — tests must copy the function

5. **4.5 Define a Trait — Write-3 [B].** In three lines (plus the trait already
   given), give `trait Area { fn area(&self) -> f64; }` an implementation for
   `struct Rect { w: f64, h: f64 }`.

6. **4.6 Default Methods — Predict [B].**
   ```rust
   trait Area { fn area(&self) -> f64;
       fn describe(&self) -> String { format!("area={:.2}", self.area()) } }
   struct Sq(f64); impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
   fn main() { println!("{}", Sq(2.0).describe()); }
   ```
   What prints?

7. **4.7 Bounds `T: Trait` — Fix [B].** Repair the signature so it compiles.
   ```rust
   fn bigger<T>(a: T, b: T) -> T { if a > b { a } else { b } }
   ```

8. **4.8 `impl Trait` Args — MCQ [B].** In `fn f(a: impl Display, b: impl Display)`,
   the two parameters are:
   A. guaranteed the same type
   B. two independent anonymous types — `a` could be `i32`, `b` a `String`
   C. always `String`
   D. illegal — Rust rejects two `impl Trait` params

9. **4.9 RPIT + `use<'a>` — Predict [A].** (Rust 2024) You delete `+ use<'a>` from
   `fn words<'a>(text: &'a str) -> impl Iterator<Item = &'a str>`. What happens?
   A. Compile error E0277
   B. Still compiles — in 2024 the iterator already captures `'a` by default
   C. The function must be renamed
   D. `words` now returns owned `String`s

10. **4.10 `dyn` + Object Safety — Predict [B].** Using the lesson's `total`
    over `Sq(2.0)` and `Rect { w: 3.0, h: 4.0 }`, what prints?
    A. `4`  B. `12`  C. `16`  D. compile error — mixed types in one slice

11. **4.11 Upcasting `dyn` — Write-3 [A].** Write the one-line function that
    takes `&dyn Sub` and returns it as `&dyn Super` (no cast helper, no
    `.clone()`), given `trait Sub: Super`.

12. **4.12 Generics `<T>` — MCQ [B].** In the lesson, `impl<T: Clone> Wrap<T>`
    adds `dup`. Which types get `dup`?
    A. every `T`
    B. only `T`s that are `Clone`
    C. only `i32`
    D. none — `Clone` bounds are ignored on impl blocks

13. **4.13 Associated Types — Predict [B].** `use_out(Celsius(21.0))` returns a
    value whose type is:
    A. whatever the caller chooses at the call site
    B. `f64`, fixed by `Celsius`'s impl (`type Output = f64;`)
    C. `String`
    D. compile error — associated types can't be returned

14. **4.14 Derive Macros — Fix [B].** This won't sort. Smallest fix?
    ```rust
    #[derive(Debug)]
    struct Priority(u8);
    fn main() { let mut v = vec![Priority(2), Priority(1)]; v.sort(); }
    ```

15. **4.15 Closures Capture — Predict [B].**
    ```rust
    let mut count = 0;
    let mut inc = || { count += 1; count };
    println!("{} {}", inc(), inc());
    ```
    What prints?

16. **4.16 `Fn` / `FnMut` / `FnOnce` — MCQ [B].** The weakest correct bound for
    a parameter accepting the pure closure `|n| n + 1` is:
    A. `FnOnce`  B. `FnMut`  C. `Fn`  D. `Fn + Clone`

17. **4.17 Iterator Adapters — Predict [B].**
    ```rust
    let nums = [1, 2, 3, 4];
    let doubled: Vec<i32> = nums.iter().map(|n| n * 2).filter(|n| *n > 4).collect();
    println!("{:?}", doubled);
    ```
    What prints? (Lesson comment says `[6, 8]` — verify by hand.)

18. **4.18 Consumers — Write-3 [B].** In three lines, sum the lengths of
    `let words = ["a", "bb", "ccc"];` using `fold(0, …)` instead of `sum()`.

19. **4.19 `Box<T>` Recursion — Fix [B].** Smallest change that compiles?
    ```rust
    enum L { End, Next(i32, L) }
    ```

20. **4.20 `Rc` / `Arc` + `Weak` — Predict [B].** With the lesson's `a`/`b` tree:
    after `let b = Rc::new(Node::Branch(vec![Rc::clone(&a)]));`, then
    `drop(b);`, `Rc::strong_count(&a)` prints:
    A. `2` then `2`  B. `2` then `1`  C. `1` then `0`  D. panic

21. **4.21 `RefCell` / `Cell` — Fix [A].** This panics at runtime ("already
    borrowed"). Fix it without changing the printed result `[1, 2, 3]`.
    ```rust
    let r = RefCell::new(vec![1, 2]);
    let borrowed = r.borrow();
    r.borrow_mut().push(3);
    println!("{:?} {:?}", borrowed, r.borrow());
    ```

22. **4.22 `Cow` Clone-on-Write — Predict [B].** `shout_or_borrow` returns
    `Cow::Borrowed(s)` unchanged when every char is alphabetic, else
    `Cow::Owned(s.to_uppercase())`. What does the lesson's `main` print?
    A. `ABC A1`  B. `abc A1`  C. `ABC a1`  D. `abc a1`

23. **4.23 `Pin` Futures Preview — MCQ [A].** The lesson pins futures because:
    A. pinned futures run faster
    B. a future may hold references to its own locals across `.await` points,
       so moving it after it starts polling could invalidate those references
    C. `Pin` makes a future `Sync`
    D. unpinned futures cannot be created lazy

24. **4.24 Project: Shape Engine — Write-3 [A].** Write the parse arm (three
    lines) that turns the token pattern `["circle", r]` into
    `Ok(Box::new(Circle { radius: … }))`, returning a `String` error on bad
    input (you may use `?` with `map_err`).

25. **Appendix 4.1 Modules & Crates — MCQ [B].** "Private" means an item is
    visible:
    A. only inside its own function
    B. inside its own module and that module's child modules
    C. anywhere in the same file
    D. nowhere until marked `pub`

26. **Appendix 4.2 Traits — Predict [B].** `sq.describe()` (Sq, no override) vs
    `r.describe()` (Rect, overridden) in the appendix example print:
    A. both `"shape with area …"`
    B. Sq: `"shape with area 9.00"`; Rect: `"2x4 rect"`
    C. both `"2x4 rect"`
    D. compile error — default methods can't be overridden

27. **Appendix 4.3 Generics — Fix [B].** Same disease as Q7, different patient.
    Add the missing bound:
    ```rust
    fn biggest<T>(a: T, b: T) -> T { if a > b { a } else { b } }
    ```

28. **Appendix 4.4 Closures & Iterators — Write-3 [B].** From
    `vec!["pear", "fig", "banana", "kiwi"]`, in three lines: keep words longer
    than 3 letters, uppercase them, collect into `Vec<String>`.

29. **Appendix 4.5 Smart Pointers — MCQ [A].** One-line ownership/thread summary:
    A. `Box` many owners/threads; `Rc` one owner/any thread; `Arc` one owner/one thread
    B. `Box` one owner/any thread; `Arc` many owners/threads; `Rc` many owners/one thread
    C. all three identical except spelling
    D. `Rc` is for threads, `Arc` is single-threaded

30. **Appendix 4.6 Project: Shape Engine — Write-3 [A].** Write a 3-line test
    (inside `#[cfg(test)] mod tests`) asserting a mixed `&dyn Shape` slice of
    `Circle { radius: 1.0 }` and `Rect { w: 2.0, h: 3.0 }` totals
    `PI + 6.0` (epsilon compare, as in the lesson).

**Unit 5 — Real Programs**

31. **5.1 `thread::spawn` / `join` — Predict [B].** The thread sums `1..=100`.
    After `handle.join()`, what value does the lesson print as `total`?
    A. `100`  B. `5050`  C. `4950`  D. `None`

32. **5.2 Scoped Threads — MCQ [B].** Why can the scoped threads read `data`
    while `thread::spawn` closures cannot?
    A. scoped threads run on the main thread
    B. `scope` guarantees all its threads finish (join) before borrowed data
       can be dropped, so plain borrows are safe there
    C. `data` is secretly cloned
    D. scoped threads ignore the borrow checker

33. **5.3 `Send` / `Sync` Rules — Fix [B].** Make it compile by changing only the
    shared-pointer type (keep the thread code).
    ```rust
    fn main() {
        let shared = std::rc::Rc::new(vec![1, 2, 3]);
        std::thread::spawn(move || println!("{:?}", shared)).join().unwrap();
    }
    ```

34. **5.4 `mpsc` Channels — Predict [B].** Two producers send `1,2,3` and
    `4,5,6`; the lesson sorts the collected vec. Final print?
    A. `[1, 2, 3]`  B. `[4, 5, 6]`  C. `[1, 2, 3, 4, 5, 6]`  D. nondeterministic, unsortable

35. **5.5 `Arc<Mutex>` Counter — Predict [B].** Four threads each add 1 under
    the lock. Final print?
    A. `count = 0`  B. `count = 4`  C. between 1 and 4  D. poisoned-lock panic

36. **5.6 `RwLock` + Poisoning — MCQ [A].** A writer panicked while holding the
    write lock. The lesson's approved recovery pattern is:
    A. delete the lock and start over silently
    B. `match lock() { Ok(g) => …, Err(p) => … }` — audit the data, then
       recover the guard via `p.into_inner()` only if it's still consistent
    C. call `lock()` again until it works
    D. `unsafe` transmute past the poison

37. **5.7 Atomics & Orderings — MCQ [A].** The lesson's safe default ordering
    for a beginner is:
    A. `Relaxed`  B. `Acquire`  C. `Release`  D. `SeqCst`

38. **5.8 Futures Are Lazy — Predict [B].**
    ```rust
    let _fut = async { println!("this does NOT print yet"); };
    println!("created, not run");
    ```
    Output?
    A. both lines  B. `this does NOT print yet` then `created, not run`
    C. only `created, not run`  D. compile error — unused future

39. **5.9 Executors (Tokio) — MCQ [B].** Does `std::future::block_on` exist?
    A. yes, since Rust 1.75
    B. no — std ships futures but no executor; you bring a runtime (Tokio etc.)
    C. yes, but only on Windows
    D. yes, as `std::block_on`

40. **5.10 `select!` / `join!` — Predict [A].** `join_pair()` awaits
    `async { 1 }` and `async { 2 }`; `select_first()` races 1 ms vs 60 s sleeps.
    Results?
    A. `(1, 2)` and `"timed out"`
    B. `(1, 2)` and `"slow branch"`
    C. panic and `"timed out"`
    D. `(2, 1)` and `"timed out"`

41. **5.11 `MutexGuard` Across Await — Fix [A].** Restructure this shape so the
    guard is dead before the await (write the corrected 3-line skeleton):
    ```rust
    async fn bad(m: &Mutex<i32>) { let g = m.lock().unwrap(); other().await; }
    ```

42. **5.12 `#[test]` + `cargo test` — Predict [B].** A passing test contains
    `println!("hello from test");`. Running plain `cargo test`, the output shows:
    A. `hello from test` inline with the pass line
    B. nothing — test stdout is captured; add `-- --nocapture` to see it
    C. a compile warning
    D. the test is marked failed

43. **5.13 Doc-Tests — MCQ [B].** You change `add` so `add(2, 3)` returns `6`,
    but forget the `///` example still asserts `5`. What catches it?
    A. `cargo build`  B. `cargo clippy`  C. `cargo test` (doc-test fails)
    D. nothing — docs are comments

44. **5.14 Print-Debugging — Predict [B].** `dbg!(expr)` returns:
    A. `()`  B. a `String` of the debug text
    C. the expression's own value, unchanged (plus stderr printing)
    D. `Option<expr>`

45. **5.15 Clippy / Fmt — MCQ [B].** The CI lint gate in the lesson is:
    A. `cargo clippy` alone
    B. `cargo clippy -- -D warnings` (warnings become errors)
    C. `cargo fmt --check`  D. `cargo audit`

46. **5.16 `Cargo.toml` Profiles/Features — MCQ [B].** `version = "1"` permits:
    A. only exactly `1.0.0`
    B. `>=1.0.0, <2.0.0` (any 1.x)
    C. `>=1.0.0, <1.1.0`
    D. any future version including 2.x and 3.x

47. **5.17 Lockfiles & Versions — Write-3 [B].** Write the three shell commands:
    (1) show the dependency tree, (2) update within semver, (3) the CI flag
    that builds using only the committed lockfile.

48. **5.18 docs.rs Publishing — MCQ [B].** `cargo package` vs `cargo publish`:
    A. identical — both upload
    B. `package` builds/previews the upload tarball locally; `publish` uploads it
    C. `package` uploads; `publish` only previews
    D. `package` is for binaries only

49. **5.19 Workspace Layout — MCQ [B].** The one-line benefit the lesson claims:
    A. each member gets its own `Cargo.lock`
    B. one lockfile (and shared target/build cache) for all members
    C. workspaces compile without `Cargo.toml`
    D. members cannot depend on each other

50. **5.20 Final Project: CLI Tool — Write-3 [A].** Inside `run()`, write the
    three lines that take the first CLI argument or return
    `Err(CliErr::Usage("usage: wordcount <file>".into()))`.

**Unit 6 — Advanced Language**

51. **6.1 Lifetime Bounds — MCQ [B].** `T: 'a` in plain words:
    A. `T` must be a reference
    B. nothing inside `T` may point at data that dies before period `'a` ends
    C. `T` runs for exactly `'a` seconds
    D. `T` must implement `Display`

52. **6.2 Higher-Ranked Trait Bounds — MCQ [A].** `for<'a> Fn(&'a str) -> &'a str`
    promises:
    A. it works for one specific lifetime the compiler picks
    B. it works for *every* lifetime `'a` a caller brings
    C. it never takes references
    D. it is identical to `dyn Fn`

53. **6.3 GATs — Fix [A].** This trait is missing the bound the lesson insists
    on. Add it:
    ```rust
    trait Lending { type Item<'a>; fn next_ref(&mut self) -> Option<Self::Item<'_>>; }
    ```

54. **6.4 Sealed & Extension Traits — Predict [B].** The lesson's `main` prints
    `Token.act()` and `"hello".shout()`. Output?
    A. `go HELLO!`  B. `go hello`  C. `HELLO! go`  D. compile error — sealed blocks `main` too

55. **6.5 `macro_rules!` Basics — Predict [B].** `let m = kv!["a" => 1, "b" => 2,];`
    (trailing comma included). Which assertion is safe?
    A. `println!("{:?}", m)` prints in that exact order
    B. `m.len() == 2 && m["a"] == 1`
    C. `m["c"] == 0`
    D. the trailing comma is a compile error

56. **6.6 Proc Macros — MCQ [B].** Difference between a *derive* and an
    *attribute* macro:
    A. derives add trait implementations; attribute macros rewrite the fn/item
    B. derives run at runtime; attributes at compile time
    C. derives need `unsafe`; attributes don't
    D. there is no difference

57. **6.7 `const fn` & Const Generics — Predict [B].** The lesson's `main`
    prints `{FOUR}`, `b.data` (after `fill(9)`), and `b.len()`. Output?
    A. `4 [9, 9, 9] len=3`  B. `2 [0, 0, 0] len=3`
    C. `4 [9, 9, 9] len=0`  D. compile error — `const fn` can't be called at runtime

58. **6.8 `#[cfg]` & Features — MCQ [B].** A *feature* vs `debug_assertions`:
    A. both are written in Rust code
    B. feature = opt-in Cargo.toml switch (may enable a dependency);
       `debug_assertions` = a fact about the build profile (debug vs release)
    C. feature affects runtime speed; `debug_assertions` selects crates
    D. they are synonyms

59. **6.9 AFIT — MCQ [A].** Why isn't `async fn` in traits `dyn`-compatible?
    A. async functions are banned in traits
    B. each impl returns a different opaque future type — no single vtable
       signature exists
    C. `dyn` cannot hold `String`s
    D. futures are always `Sync`, and `dyn` requires `!Sync`

60. **6.10 `Future` & `poll` — Predict [A].** Manually polling the lesson's
    `OneShot(false)` (first poll sets the flag, returns `Pending`):
    A. first poll `Ready(42)`, second poll panics
    B. first poll `Pending`, second poll `Ready(42)`
    C. both polls `Pending` forever
    D. `Ready(42)` immediately, flag irrelevant

61. **6.11 `Stream` — MCQ [B].** A stable `Stream` trait in `std` today (per
    the lesson)?
    A. yes — `std::stream::Stream` since 1.75
    B. no — use `futures::StreamExt` / `tokio-stream`, or `next().await` loops
    C. yes, but only with `#![feature(stream)]` on stable
    D. streams were removed in 2024

62. **6.12 Five Unsafe Operations — Write-3 [B].** Name the five unsafe
    operations in three lines (grouping allowed), matching the lesson's list.

63. **6.13 Raw Pointers — MCQ [B].** Casting between `*const T` and `*mut T`
    requires an `unsafe` block?
    A. yes — all pointer casts are unsafe
    B. no — creating/casting pointers is safe; *dereferencing* is the unsafe op
    C. yes on Windows only  D. only `*mut → *const` is unsafe

64. **6.14 `MaybeUninit` / `ManuallyDrop` — Fix [A].** This code reads
    uninitialised memory. Smallest correct repair?
    ```rust
    let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
    println!("{:?}", unsafe { slot.assume_init() }); // UB here
    ```

65. **6.15 `static mut` — Predict [B].** `main` calls `bump()` twice on the
    lesson's counter. Output?
    A. `1 2`  B. `0 0`  C. `2 2`  D. compile error — deny-by-default blocks `main`

66. **6.16 Advanced Traits Checklist — Write-3 [A].** Rewrite the lesson's
    `render_all(items: &[&dyn Render]) -> Vec<String>` generically, in three
    lines (`fn render_all<T: Render>(…)`), and add nothing else. (The gate's
    deeper parts — HRTB/GAT/macro/unsafe sketches — are rehearsed in Q51–Q64.)

### 2.2 Answer key (with explanations)

**Unit 4**

1. **A.** `mod name;` loads a file; `mod name { … }` is inline. `use` imports
   names — it doesn't declare modules. (Accountant picture: file module =
   separate folder; inline = drawer in the same cabinet.)
2. **B-fix:** give `Account` a constructor and a getter, keep the field private:
   ```rust
   mod bank {
       pub struct Account { cents: i64 }
       impl Account {
           pub fn new(cents: i64) -> Self { Self { cents } }
           pub fn balance(&self) -> i64 { self.cents }
       }
   }
   fn main() { let a = bank::Account::new(500); println!("{}", a.balance()); }
   ```
   *Why:* the invariant (J2) is "balance set only through the window that checks it".
3. **C.** `self` in the group imports `io` itself; `Read` imports the trait.
   Without `self`, `io::Error` would not resolve from that `use` alone.
4. **C.** Integration tests are separate crates; they import the lib by its
   crate name. `crate::`/`super::` only work *inside* the lib.
5. **B:**
   ```rust
   impl Area for Rect {
       fn area(&self) -> f64 { self.w * self.h }
   }
   ```
   (Rectangles: width × height — the one fact only `Rect` knows, J9.)
6. **`area=4.00`** — `describe` is the default body; it calls Sq's `area()`
   (`2.0 * 2.0 = 4.0`) formatted to two decimals.
7. **B-fix:** `fn bigger<T: PartialOrd>(a: T, b: T) -> T { … }` — `>` needs
   `PartialOrd` written in the signature (bounds are checked once, at the
   definition; Appendix 4.3's gotcha).
8. **B.** Each `impl Trait` in arg position is its *own* anonymous generic
   parameter. If both must be the same type, write `<T: Display>(a: T, b: T)`
   (lesson 4.8 gotcha).
9. **A → B.** **B.** In Rust 2024, RPIT captures all in-scope lifetimes by
   default; `+ use<'a>` *restricts* capture. Dropping it still compiles here.
   (Caveat filed in §4: the lesson's "type/const params always captured"
   wording deserves a toolchain check.)
10. **C (`16`).** Sq(2.0) → 4.0; Rect 3×4 → 12.0; total 16.0 printed by the
    lesson as `16` — that mixed-type slice is exactly what `dyn` is for.
11. **A:**
    ```rust
    fn as_super(x: &dyn Sub) -> &dyn Super { x }
    ```
    Automatic upcast: filing the specialised form under the general heading (J15).
12. **B.** The bound on the impl block restricts that impl's methods to types
    meeting it — only `Clone` types get `dup`.
13. **B.** Associated types are fixed *per impl* (J17): Celsius always outputs
    `f64`; the caller of `use_out` doesn't get to choose.
14. **B-fix:** add the ordering derives: `#[derive(Debug, PartialOrd, Ord)]`
    (Eq/PartialEq come along for a tuple struct of `u8` in a full solution;
    `sort()` needs `Ord`, and deriving `Ord` requires `PartialOrd` + `Eq` +
    `PartialEq`). *Note for the course team:* the lesson's Try-it hints this
    but the checkpoint doesn't test the Eq requirement — worth one gotcha line.
15. **`1 2`** — first call increments 0→1 and returns 1; second gives 2.
    (`inc` is `FnMut`: it mutates its capture, J19.)
16. **C (`Fn`).** Weakest bound that works (lesson 4.16): pure closures are `Fn`,
    which also satisfies `FnMut`/`FnOnce` requirements, but `Fn` is the honest
    signature for "call me any number of times."
17. **`[6, 8]`** — doubled `[2,4,6,8]`, filtered to `> 4`. (And with no
    `collect`, nothing would run at all — laziness, J20.)
18. **B:**
    ```rust
    let total: usize = words.iter().fold(0, |acc, w| acc + w.len());
    ```
    One line is enough; three granted for spacing. `fold` starts at 0 and
    accumulates — a running total column.
19. **B-fix:** `enum L { End, Next(i32, Box<L>) }` — the `Box` replaces the
    infinitely-large recursive part with a fixed-size claim ticket (J22);
    without it the compiler rejects E0072 ("infinite size").
20. **B (`2` then `1`).** Cloning the `Rc` bumps the tally to 2 (main + the
    Branch node); dropping `b` decrements it back to 1 (J23).
21. **A-fix:** end the shared borrow before the mutable one:
    ```rust
    let r = RefCell::new(vec![1, 2]);
    r.borrow_mut().push(3);
    println!("{:?} {:?}", r.borrow(), r.borrow());
    ```
    (Or scope `let borrowed = r.borrow(); … drop(borrowed);` before mutating —
    but then the print order changes; the snippet above is the smallest honest
    repair. Runtime alarm instead of compile-time refusal: J24.)
22. **B (`abc A1`).** `"abc"` is all-alphabetic → borrowed unchanged; `"a1"` is
    not → owned uppercase `"A1"`. The whole point of `Cow`: pay only when needed.
23. **A → B.** **B.** Pinky-swear picture in the lesson gotcha: moving pinned
    data after the first poll is what breaks (J26). (Precision caveat: see §4
    on `Pin<Box<…>>` itself remaining movable.)
24. **A:**
    ```rust
    ["circle", r] => {
        let r: f64 = r.parse().map_err(|_| format!("bad radius: {r}"))?;
        Ok(Box::new(Circle { radius: r }))
    }
    ```
    `Box` = storeroom box for the unknown-at-compile-time concrete type;
    `dyn Circle`-erasure comes from the `Box<dyn Area>` return type (4.24 gate Q1).
25. **B.** Private = own module + descendants. Not "same file" (two modules can
    share a file and still not see each other's privates).
26. **B.** Default body for Sq (`3.0² = 9.00`); Rect's override wins for Rect.
27. **B-fix:** `fn biggest<T: PartialOrd>(a: T, b: T) -> T { … }` (same repair
    as Q7 — deliberately repeated in the appendix; see §3 on duplication).
28. **B:**
    ```rust
    let big: Vec<String> = vec!["pear", "fig", "banana", "kiwi"]
        .into_iter().filter(|w| w.len() > 3)
        .map(|w| w.to_uppercase()).collect();
    ```
    Result: `["PEAR", "BANANA", "KIWI"]` ("fig" dropped). Pipeline = formula
    column recalculated only at `collect` (J20).
29. **B.** `Box`: one owner, heap, any thread. `Arc`: many owners, atomic tally,
    threads OK. `Rc`: many owners, plain tally, one thread only (`!Send`).
30. **A:**
    ```rust
    let a = Circle { radius: 1.0 }; let b = Rect { w: 2.0, h: 3.0 };
    let mixed: [&dyn Shape; 2] = [&a, &b];
    assert!((total_area(&mixed) - (std::f64::consts::PI + 6.0)).abs() < 1e-9);
    ```
    Floats need the epsilon, not `==` (Appendix 4.6 gotcha) — like comparing
    rounded ledger totals: allow a penny of rounding tolerance.

**Unit 5**

31. **B (`5050`).** Sum 1..=100 = 5050 (the classic Gauss classroom sum — a
    nice accountant-friendly anchor: pair 1+100, 2+99, …).
32. **B.** The scope is a room everyone must exit (join) before the borrowed
    data can be shredded — that's why plain borrows are safe inside it (J33).
33. **B-fix:** `let shared = std::sync::Arc::new(vec![1, 2, 3]);` — `Rc`'s
    tally is a plain counter (`!Send`); `Arc`'s is atomic (J23/J34).
34. **C (`[1, 2, 3, 4, 5, 6]`).** Arrival order between two producers is a race,
    but the lesson sorts before printing — deterministic after the sort. (The
    `for_each`/iterator ends only when the *last* `Sender` drops, 5.4 checkpoint.)
35. **B (`count = 4`).** The mutex is the bathroom lock (J36): increments
    serialise, none lost. Without it you'd have the lost-update race.
36. **B.** Poison means "writer fainted mid-entry": audit first, recover via
    `into_inner()` only if the data is still consistent (J36/J37).
37. **D (`SeqCst`).** Strongest ordering, the lesson's "start here" default
    (J38). Weaker orderings only "optimise consciously."
38. **C (only `created, not run`).** Un-awaited/un-polled futures never execute
    their body — clippy's `unused_future` warns about exactly this (5.8).
39. **B.** Std has futures but no executor/`block_on` in the std API the lesson
    targets; you bring Tokio (J40). (Version-claim caveat: §4.)
40. **A (`(1, 2)`, `"timed out"`).** `join!` = both deliveries; `select!` = first
    finisher wins (1 ms beats 60 s) and the loser is dropped (J41).
41. **A:**
    ```rust
    async fn fixed(m: &Mutex<i32>) {
        let value = { *m.lock().expect("poisoned") }; // guard drops at }
        other(value).await;                            // await with no lock held
    }
    ```
    Copy out, drop the key, *then* wait (J42). (`other` here stands for the
    lesson's generic awaited work.)
42. **B.** Captured = hidden in the bin (J43); `-- --nocapture` shows it.
43. **C.** Doc examples are executed by `cargo test` — "documentation you can't
    let rot" (5.13). `cargo build` alone would pass happily.
44. **C.** `dbg!` prints to stderr *and* returns the value unchanged — the
    swiss-army "inspect this" macro (5.14).
45. **B.** `-D warnings` promotes every clippy lint to a build failure in CI
    (J45).
46. **B.** Semver requirement `"1"` = `>=1.0.0, <2.0.0` (J46). (Remember: for
    0.x crates the major-version rules differ — worth one clause in 5.16.)
47. **B:**
    ```powershell
    cargo tree
    cargo update
    cargo build --locked
    ```
    (5.17: tree = who-depends-on-what; update stays within semver; `--locked`
    builds only from the committed lockfile.)
48. **B.** `package` = rehearsal/packing preview; `publish` = posting it (J48).
49. **B.** One lockfile + shared build cache; one bad update can affect all
    members (5.19 gotcha) — hence per-crate `cargo update -p`.
50. **A:**
    ```rust
    let path = std::env::args().nth(1)
        .ok_or_else(|| CliErr::Usage("usage: wordcount <file>".to_string()))?;
    ```
    (Two lines; a third blank/`let` line is within tolerance. Matches the
    skeleton's `args[1] or Err(Usage)` TODO without panicking on missing args.)

**Unit 6**

51. **B.** Contained references must live at least as long as `'a` (J51).
52. **B.** `for<'a>` = standing order for *every* lifetime (J52), vs elision
    fixing one.
53. **A-fix:** `trait Lending { type Item<'a> where Self: 'a; fn next_ref(&mut self) -> Option<Self::Item<'_>>; }`
    — without `where Self: 'a`, the trait is rejected because `Item<'a>` may
    outlive `Self` (6.3 Try-it).
54. **A (`go HELLO!`).** `Token` is in the sealed set (impl'd inside the crate);
    `"hello".shout()` works because `Shout` is in scope via the extension trait
    (J54, 6.4 gotcha).
55. **B.** HashMap *iteration/Debug order* is unspecified — the safe assertions
    are about contents (`len`, lookups), not printed order. Trailing comma is
    explicitly allowed by the `$(,)?` tail in `kv!` (6.5).
56. **A.** Derive adds impls (autocopy, J18); attribute rewrites the item
    (`#[tokio::main]`, `#[test]` — 6.6 checkpoint).
57. **A (`4 [9, 9, 9] len=3`).** `square(2) = 4` at compile time; `fill(9)`
    overwrites all three slots at runtime; `len()` is the type's `N = 3`
    (J57). `const fn` called at runtime is fine — "same code" (6.7 Idea).
58. **B.** Feature = Cargo.toml opt-in switch; `debug_assertions` = build-profile
    fact (J58, 6.8 checkpoint).
59. **B.** Each impl's future is a different opaque type (J59) — there is no
    single instruction card for the vtable (J14).
60. **B.** First poll: flag `false→true`, returns `Pending` (cook not done, bell
    not yet rung — J60). Second poll: `Ready(42)`.
61. **B.** Per the lesson: no stable std `Stream` — `futures`/`tokio-stream`
    provide it (J61). (Version caveat: §4.)
62. **B (three lines, five items):**
    ```text
    (1) dereference a raw pointer · (2) call an unsafe fn/method
    (3) access/modify static mut · (4) implement an unsafe trait
    (5) access a union field
    ```
    (6.12 checkpoint verbatim — creating a raw pointer or *defining* an
    `unsafe fn` are not themselves on the list.)
63. **B.** Casts/creation safe; dereference is op #1 (J62/J63).
64. **A-fix:** write before you promise:
    ```rust
    let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
    slot.write(42);
    println!("{:?}", unsafe { slot.assume_init() });
    ```
    The SAFETY comment is load-bearing: `assume_init` on unwritten memory is UB
    (J64). `Option<i32>` would be the safe-memory alternative here.
65. **A (`1 2`).** Each `bump()` adds 1 through the raw pointer + `UnsafeCell`
    (the 2024-sanctioned spelling, 6.15). Deny-by-default blocks *references*
    (`&COUNTER`), not the `&raw mut` route the lesson uses.
66. **A:**
    ```rust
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

## 3. Motivation audit

Lens: a career-switcher with 1 hour/day who needs to know *what job task this
unlocks* by the end of the week. "Quit points" are lessons where the payoff is
abstract, deferred, or invisible — and where the learner is simultaneously
paying a jargon tax (§1). Ordered by severity within the audit; global ranking
is §5.

1. **5.9 Executors (Tokio) — the biggest single quit risk in U5.** The Idea is
   three dense sentences about versions, compilers and companion crates before
   the learner writes a line:
   > "Tokio alone is verified in `companions/async-web` (its demo binary uses
   > `Runtime::block_on`, no C compiler needed); reqwest/rustls was executed in
   > `companions/async-web` against a local axum server using the repo-local
   > gcc (`.toolchain/mingw64/bin`, gitignored) — `ring` needs that C compiler."

   A career-switcher reads: *I need a C compiler to fetch a web page?* The
   payoff promised by `LESSONS.md` Unit 5 ("ship a tested, documented CLI")
   is a *wordcount* — no network needed at all. **Fix:** move the reqwest/C-compiler
   material to an optional callout ("Boss level, later"); lead 5.9 with the
   tokio-only hello-async (which the Try-it already contains) and promise the
   concrete artefact: "by 5.10 you'll fetch a web page and print its size —
   the first program you've written that talks to the internet." Also resolve
   the contradiction with `LESSONS.md` flagged in §4 (F1) — a learner who
   finds two opposite claims about whether this was even tested will trust
   neither.

2. **Unit 6 as a whole (6.1–6.16) — the "deep end" quit.** The preamble
   ("the parts tutorials skip and code reviews assume") plus sixteen
   acronym-led lessons (HRTB, GAT, AFIT…) with **no project at all** — 6.16's
   "deliverable is judgement" is the antithesis of what motivates this persona
   (a portfolio artefact to show an interviewer). **Fixes:** (a) add a
   framing line to the unit header: "You don't need most of this for your first
   tech job. This unit teaches you to *read* senior developers' code without
   panicking — treat it as a dictionary, not a ladder. Skim the ‘you will meet
   this when…’ line in each lesson; do the Checkpoint, skip the Try-it if
   tired." (b) Attach one visible artefact: e.g. 6.16 becomes "read this real
   40-line signature set from a crate you'll actually use (serde/tokio docs)
   and annotate each part" — annotation is a doable, showable thing.

3. **4.9 RPIT + `use<'a>` and 4.23 `Pin` preview — difficulty before relevance.**
   Both demand fluency in lifetimes/futures *before* the payoff units (5.8+).
   4.23's Try-it even says "note `+ Send` bound needed for `tokio::spawn`" —
   `Send` hasn't been taught yet (5.3). A learner at 6 p.m. after work hits
   "precise capturing" and concludes the course just got hard forever.
   **Fix:** mark both lessons "Preview — skim now, understand properly at
   5.8/5.9" (4.23 already half-says this with "Full async story: Unit 5.3"
   [sic — should be 5.8; see §4]), and strip the `use<'a>` capture-rules
   sentence down to "2024 rule: by default it captures everything; tutorials
   written before 2024 may look different — that's why."

4. **4.20–4.22 `Rc`/`Arc`/`Weak` → `RefCell`/`Cell` → `Cow` — three abstract
   ownership tricks back-to-back, each with new notation (`!Send`, `iff`,
   `Borrowed/Owned`).** None has a workplace story in the lesson. **Fix:** one
   motivating sentence each, accountant-flavoured: `Rc`/`Arc` = "several
   departments sharing one master ledger copy"; `Weak` = "a sticky note saying
   ‘see also: parent file’ that doesn't keep the parent file alive";
   `RefCell` = "an amending pencil with an alarm"; `Cow` = "photocopy only if
   you must correct it." Also *defer* the `Send/Sync` sentences (J24) — they
   triple the load for zero payoff two lessons later.

5. **5.3 + 5.6 + 5.7 (`Send`/`Sync`, `RwLock` poisoning, atomics/orderings) —
   three heavy concurrency concepts in five lessons.** Each is individually
   fine; together, before the learner has built anything concurrent that they
   care about, this reads as "concurrency is a swamp." 5.7 is the worst:
   "`Relaxed` (no sync), `Acquire`/`Release` (one-way sync)… Start `SeqCst`;
   optimise consciously" — a learner cannot "optimise" what they cannot yet
   picture (J38). **Fix:** insert a concrete mini-payoff between 5.5 and 5.6 —
   e.g. "Projectlet: parallel invoice-totaliser — split a 10,000-line CSV of
   invoices across 4 workers, sum with `Arc<Mutex>`, print the total; verify
   against the spreadsheet total." That single artefact makes every following
   lesson (RwLock for read-heavy reporting, atomics for a stop-flag) answer a
   felt need. For 5.7, reframe as "you may never need this in your first job;
   here's the one pattern that matters (`SeqCst` counter/stop-flag)" — honesty
   is motivating, false necessity is draining.

6. **5.16–5.19 (profiles/features → lockfiles → docs.rs publishing → workspace)
   — four lessons of no-code administration before the final project.** For a
   career-switcher, publishing (5.18) is actually motivating ("put it on
   crates.io!") but it's buried between two version-management lessons, and
   none of the four ends with anything runnable. **Fix:** reorder or compress:
   teach 5.16/5.17 merged ("versions & the frozen price list"), move publishing
   to *after* 5.20 as the victory lap ("now publish your wordcount"), and give
   5.19 a 10-line runnable workspace demo (core+cli) instead of TOML alone.
   As sequenced, a tired learner must spend ~40 minutes of evenings on
   `Cargo.lock` policy before touching the final project — prime quit window.

7. **4.24 / Appendix 4.6 Shape Engine — the unit's only project is shapes.**
   Shapes are the canonical "hello, abstraction" example, but for an
   ex-accountant, weeks of `Sq`/`Rect`/`Circle` before any money-shaped program
   undersells the "why should I care." U5's wordcount (invoice-counting's
   cousin) is money-adjacent but still arrives at 5.20. **Fix:** keep shapes
   (code reviews do use them) but add a one-paragraph bridge at 4.24's head:
   "Notice `parse_shape`: text in, validated object out, errors as values.
   That is *exactly* the skeleton of an invoice-import tool — the shape names
   change, the architecture doesn't." And/or offer the same engine with
   `Invoice { amount_cents, vat_rate }` types as an alternate Try-it. The
   learner who sees their target job in the project stays.

8. **6.13–6.15 unsafe trio (`*const` casts, `MaybeUninit`, `static mut`) — fear
   without payoff.** "`assume_init` on uninitialized memory is UB (instant
   undefined behaviour)" is true and terrifying; a career-switcher aiming at
   backend/CLI roles will reasonably ask "why am I here?" **Fix:** each lesson
   gets a "when you'll actually meet this" line: 6.13 — "when a C library hands
   you a pointer (Unit 8 wraps one properly)"; 6.14 — "almost never directly;
   meet it so `unsafe` blocks in other people's code stop looking like magic";
   6.15 — "the safe replacements (`OnceLock`) are the takeaway; `static mut` is
   what the compiler now refuses for your own good." Permission to skim is
   motivating; compulsory dread is not.

9. **The appendix duplication (4.1–4.6 again, longer).** Micro-lessons end at
   4.24 with a gate ("Pass all four → Unit 5"), then the file continues with
   six chapter-length re-teachings of 4.1–4.6. A learner who doesn't read the
   preamble of the appendix will feel they've been sent backwards — "didn't I
   just do modules?" — during scarce evening hours. **Fix:** banner at the
   appendix head (currently only in the section intro line): "Optional deeper
   versions of 4.1–4.6 for when you want the long explanation. You may skip
   straight to Unit 5 — the micro-lessons already covered this." Nothing in
   the micro gate warns about the extra ~800 lines; that silence itself is a
   dropout risk.

10. **5.20's "upgrade path" deflation.** After building a hand-rolled CLI, the
    lesson's last words are: "Then upgrade path: `clap` + `anyhow`/`thiserror`
    (LIBRARIES.md §2–3)." For this persona: *I just built it by hand and now I
    learn the real way uses three more names?* **Fix:** reframe as graduation:
    "You now know what `clap` abstracts away, because you typed it yourself —
    that's why this course hand-rolls first. Unit 7 swaps in the libraries."
    Same content, opposite emotion.

Also worth naming (not quit points, but quiet wins to keep): 4.2's bank-account
example is *perfect* for this persona — more of that register (invoices,
ledgers, balances) in 4.5–4.13 would convert abstract traits/generics into felt
relevance. The `Area` trait totals a column of shapes the way an accountant
totals a column of invoice lines (4.10's `total` is literally a column sum) —
say so explicitly once and the whole unit's motivation lifts.

---

## 4. Suspected factual errors about Rust (flagged, not fixed)

Confidence = my confidence that the statement as written is wrong or
misleading. "Verify" = cheapest check. Per instructions, lesson files were not
edited.

| # | Location | Quoted claim | Why suspected | Conf. | Verify |
|---|---|---|---|---|---|
| F1 | `LESSONS.md` ll.80–90 vs `u5…` 5.9 ll.205–208 | LESSONS: "reqwest/rustls is likewise unexecuted here for the same reason" [no C compiler]. 5.9: "reqwest/rustls was executed in `companions/async-web` against a local axum server using the repo-local gcc … `ring` needs that C compiler" | Direct internal contradiction about whether the reqwest example was ever run. One of the two statements is false as written; a learner relying on either ("this is tested" / "this can't run here") may be misled. | High (contradiction is textual) | `grep` companions/async-web test logs; re-run `cargo test` there with and without the mingw `gcc` on PATH. |
| F2 | 5.9 Idea | "std has no executor and no `block_on` **(verified absent on 1.100.1)**"; 6.11 "(1.100)" | Rust's release train (1.85 in early 2025, ~9–10 releases/year) makes "1.100.1" implausible for 2026; likely a fictional/future version number presented as verified fact. Similarly 5.16 pins `rust-version = "1.88"` + edition 2024 — 1.88 is plausible mid-2025, so the course mixes real and invented version claims. | Medium | Check `rustc --version` on the target host and the Rust release history; replace "1.100(.1)" with the actual tested version. |
| F3 | 5.11 Idea + Gotcha; 4.21 Idea | 5.11: "`std::sync::MutexGuard` is `!Send`: holding it across `.await` makes the future `!Send` → `tokio::spawn` rejects at compile time"; "in local futures it blocks/deadlocks the executor"; "`Ref`/`RefMut` guards are `!Send` too". 4.21: "`RefCell` (…); guards `!Send`” | Blanket `!Send` for guards is at minimum oversimplified and probably wrong as a universal: std implements `Send` for `MutexGuard<T>` when `T: Send`, for `RwLockWriteGuard` when `T: Send`, `RwLockReadGuard` when `T: Sync`, `RefMut` when `T: Send`, `Ref` when `T: Sync` — the *practical* rule (don't hold std guards across `.await`) is right because of blocking/thread-pool starvation and `!Sync`, but the stated compile-time mechanism (`!Send` → spawn rejects) will fail to reproduce for many `T`. Learner writes the demo, it compiles, trust collapses. | Medium–High | Tiny Tokio crate: `async fn` holding `MutexGuard<i32>` across `.await`, passed to `tokio::spawn`; observe whether E0277 fires. Repeat for `RefMut<i32>`. |
| F4 | 5.1 Checkpoint; cf. 5.2 | Checkpoint: "Data a spawned thread may capture by reference? *(None — move owned data in.)*" | Overbroad: `thread::spawn` requires `'static`, so a `&'static str` (e.g. a string literal) *can* be captured by reference. "None" is correct for non-`'static` borrows but wrong absolutely. | High | Three-line spawn capturing `"hello"` by reference. |
| F5 | 4.21 Idea + Checkpoint; App. 4.5 | "`Cell<T>` (Copy types, no borrow tracking)"; checkpoint "`Cell` works on which types? *(Copy only)*" | Misleading: `Cell<T>` works for any `T` via `set`/`replace`/`take`; only `get` requires `Copy`. `Cell<String>` is common (e.g. swapping out a `String`). "Copy only" as the takeaway will make learners reject valid designs. | High | `Cell::new(String::from("x"))` + `.set(...)` compiles and runs. |
| F6 | 6.7 Gotcha | "`const fn` can't allocate (`Vec::new` is const since 1.83-ish — check your version) or do IO" | `Vec::new` has been `const fn` since Rust 1.39 (2019), not 1.83-ish. What arrived later (~1.83) was const *allocation-error handling* stabilisation work, not `Vec::new`. The parenthetical also contradicts "can't allocate" without explaining that allocation *inside* const contexts (push/grow) is the restricted part. | High | `rustc` docs / `Vec::new` stability note; compile `const V: Vec<i32> = Vec::new();` on an old toolchain mental model — it works on 1.39+. |
| F7 | 5.10 Idea | "`tokio::select!` runs the first finisher and drops the rest (**biased**; ordering + cancellation safety)" | Default `tokio::select!` is **not** biased; biased (deterministic top-to-bottom) ordering requires the explicit `biased;` keyword, and without it Tokio selects pseudo-randomly among ready branches. As written, a learner may rely on branch order that the runtime does not guarantee. | High | Tokio docs for `select!`; two immediately-ready branches, loop 100×, observe distribution; add `biased;`, observe order fixed. |
| F8 | 4.23 Idea; 6.10 Idea | 4.23: "`Pin<Box<dyn Future>>` pins a future so it can't move after first poll"; Gotcha: "moving pinned data after poll is what breaks" | Oversimplified in a way that inverts the actual API: `Pin<Box<T>>` itself (the box/pointer) remains freely movable; what `Pin` forbids is moving the *pointee* out / obtaining `&mut` to it (for `!Unpin` types). Learners commonly conclude "boxed futures can't be moved at all," which then makes `tokio::spawn` inventories confusing. | Medium | Move a `Pin<Box<dyn Future>>` between variables/threads (`Send` permitting) — compiles; try `*pinned = …`/mem::replace out of it — rejected. |
| F9 | Appendix 4.3 Idea | "in return position … which you can only build by returning one concrete type (closures from 4.4 are the classic trick)" | Too narrow: RPIT can (and in std, overwhelmingly does) return iterator adapters, `Map<…>`, custom wrapper structs, `impl Iterator` chains, etc. Closures are *one* classic case, not the only buildable one. As written it teaches a false restriction. | High | `fn f() -> impl Iterator<Item=i32> { [1,2].into_iter().map(…) }` — the lesson's own 4.8 `get_iter` is already a counterexample. |
| F10 | Appendix 4.3 Gotcha vs Idea | Idea: "the compiler checks the body *once* against the bounds, not per type" ; "generics **monomorphise** — the compiler emits one copy … per type used" | Internally tense: bodies *are* codegen'd per type after the once-only bound check. For a beginner the pair reads contradictory ("once" vs "per type") without the check-vs-codegen distinction being named. Not strictly false, but the simplification is load-bearing and unstated. | Medium | Reword-and-test: point learners to `cargo expand`/monomorphised symbols; check the sentence survives contact. |
| F11 | 6.14 Checkpoint | "*MaybeUninit* vs *Option<T>*? *(MaybeUninit = raw, no tag byte; Option tracks validity in the type.)*" | "tracks validity **in the type**" is wrong-ish: `Option`'s validity is a *runtime discriminant value* (often optimised into pointer niches, sometimes a tag byte despite the claim). "In the type" suggests a compile-time property — the opposite of the useful distinction (dynamic tag vs no tag). | Medium–High | `size_of::<Option<i32>>()` vs `size_of::<MaybeUninit<i32>>()`; `Option<NonZeroU32>` niche case. |
| F12 | 6.8 Gotcha | "`cfg!` is a **runtime-bool macro evaluating to `true`/`false` at compile time** — dead branches still type-check" | Self-contradictory phrasing: `cfg!` expands to a boolean *literal* at compile time; it is not a "runtime-bool" in any runtime sense (that's the point vs `#[cfg]`, which removes code entirely). "Dead branches still type-check" is true for `cfg!` used in `if`, but will be misread as applying to `#[cfg]`-gated items, which are removed before type-checking. | Medium | `if cfg!(debug_assertions) { … }` with a type error in the untaken branch (edition-dependent) vs `#[cfg]`-gated fn with a type error (not checked when cfg off). |
| F13 | 5.19 example vs 5.16 | 5.16 sets `edition = "2024"`; 5.19 workspace example: `resolver = "2"` | For 2024-edition workspaces the expected resolver is `"3"` (resolver 3 aligns feature-unification rules with edition 2024). Pinning `"2"` in the canonical example may silently produce 2021 resolver behaviour — or a warning/error depending on toolchain. At minimum the pairing is unexplained. | Medium | `cargo new --workspace` (2024) and compare generated resolver; `cargo check` the 5.19 snippet in a 2024 workspace. |
| F14 | 4.9 Idea | "**2024 rule:** it [RPIT] captures *all* in-scope lifetimes by default; `+ use<'a>` *restricts* capture. **Type/const params always captured.**" | Broadly right for lifetimes in edition 2024, but "always captured" for type/const *parameters* needs care: precise-capturing captures type/const parameters that are in scope/appear … the blanket "always" may overstate cases where a parameter is unused in the return type. Especially risky because the lesson explicitly contrasts itself with pre-2024 tutorials. | Low–Medium | Edition-2024 snippet: unconstrained `<T>` with `-> impl Trait` not mentioning `T`; observe capture errors. Cross-check the Rust 2024 guide's precise-capturing section. |
| F15 | 5.13 Idea/example | "Doc-test shape (shown in prose because nested fences break parsers): `/// assert_eq!(add(2, 3), 5); /// pub fn add(…)…`" | As literally transcribed this is not a runnable doctest shape: statements can't precede items at the top level a doctest extracts; a real doctest is wrapped so the `assert` sits inside a generated `main`, items go at item level, and `pub` inside a doctest `main` is illegal. A learner copying the shape gets a confusing failure in the lesson whose entire point is "docs are tested." | Medium | Paste the shape into a real crate's doc comment; run `cargo test --doc`. |
| F16 | 4.23 Idea (pointer) | "Full async story: Unit 5.3" | 5.3 is *Send/Sync Rules*; the async/futures story is 5.8–5.11. Cross-reference error (compounds J26: the lesson sends learners to the wrong unit for the definition they need). | High (textual) | Open 5.3 — no futures/poll content; 5.8 is "Futures Are Lazy". |
| F17 | 4.10 Idea | "Object-safe traits only: no generic methods, no `Self`-returning methods, **no associated consts**" (+ App. 4.2: "no associated constants") | Verify: associated *constants* — is a trait with `const X: u8;` (no methods) non-object-safe? Trait-object validity rules centre on methods/vtable entries; associated consts/types don't get vtable slots but traits *can* still be object-safe with associated types (bound via `dyn Trait<Item = …>`, as 4.13/App. 4.3 themselves demonstrate). The blanket "no associated consts" clause deserves a compile check before being taught as a rule. | Low–Medium | `trait T { const X: u8; fn f(&self); }` used as `&dyn T`. |
| F18 | 6.1 Try-it | "make `Holder` generic over a `String` field without a reference — the bound still applies" | If `Holder<'a, T: 'a>` loses its only `'a`-using field, `'a` becomes an unused lifetime parameter → E0392. The Try-it as worded walks into an error the lesson doesn't warn about (the "still applies" outcome is an error message, not a working variant). | Medium | Remove `value: &'a T` from `Holder`; compile. |
| F19 | 5.9 Idea (detail) | "⚠ rustls needs a C compiler at BUILD time (cc-rs) — VS Build Tools or mingw gcc BEFORE this lesson" [code comment] | Depends on the chosen crypto provider/backend (`ring` → `cc`; rustls with `aws-lc-rs` also builds C/asm; a pure-Rust provider path differs). Stated absolutely for "rustls," it may be wrong for the exact feature set the lesson pins (`default-features = false, features = ["rustls-tls"]`). Combined with F1, the build requirements are the least trustworthy sentences in U5. | Low–Medium | Clean-machine build of the pinned snippet; note precisely which crate invokes `cc`. |

Items checked and **not** flagged (to save the course team re-auditing them):
4.11 trait-object upcasting being stable (correct, stable since 1.86); 6.9 AFIT
stable 1.75 (correct); 6.3 GATs stable 1.65 (correct); 6.12's five unsafe
operations list (matches the Reference); 6.13 `env::set_var` unsafe in 2024
(correct); 5.16 `version = "1"` semantics for ≥1.0 crates (correct).

---

## 5. Top-10 fix list (ranked by "causes dropout" severity)

1. **Rewrite 5.9's opening**: lead with tokio-only hello-async and a concrete payoff ("fetch a page, print its size"), demote reqwest/rustls/C-compiler/companions material to an optional callout — and first resolve F1, the flat contradiction with `LESSONS.md` about whether reqwest/rustls was ever executed. A learner who hits "install a C compiler before this lesson" in week ~20 quits in week ~20.
2. **Add a Unit 6 survival framing + one visible artefact**: header copy saying "dictionary, not ladder; skim-friendly; checkpoints are the goal," plus replacing/augmenting 6.16's "deliverable is judgement" with an annotated real-world signature set the learner can show an interviewer. Sixteen acronym-led lessons with no artefact is the unit-level quit.
3. **De-jargon the 4.10–4.13 stack at first use** (`vtable`, `monomorphise`, "cardinality", dispatch) using the envelope/instruction-card and filled-in-invoice-template pictures (J14/J16/J17), and rewrite checkpoints that currently answer jargon with jargon. This is the densest unexplained-vocabulary passage in U4.
4. **Mark 4.9 (`use<'a>` precise capturing) and 4.23 (`Pin` preview) as skim-now/understand-later**, fix 4.23's wrong pointer ("Unit 5.3" → 5.8), and remove the `tokio::spawn`/`Send` dependency from 4.23's Try-it (J26/F16). Difficulty-before-relevance is the classic evening-study killer.
5. **Define "crate" in 4.1 sentence one and gloss `Send`/`Sync` at first use in 4.20** (full treatment stays at 5.3), and add the one-line lockfile definition to 4.4 (J5/J7/J23/J24/J34). Three load-bearing terms currently arrive 1–13 lessons after they're spent.
6. **Insert a concrete concurrency payoff between 5.5 and 5.6** (parallel invoice-totaliser verified against a spreadsheet total), and reframe 5.7 to "the one pattern that matters (`SeqCst`); the rest is labelled stretch" (J38, §3.5). Without a felt need, 5.3/5.6/5.7 read as a swamp.
7. **Compress/reorder 5.16–5.19**: merge profiles+lockfiles, move docs.rs publishing to after the 5.20 project as the victory lap, and give 5.19 a runnable core+cli demo instead of bare TOML (§3.6). Four evenings of administration before the final project is a prime quit window for a 1-hour/day learner.
8. **Bridge 4.24/App. 4.6 to the learner's target job** (one paragraph: `parse_shape` *is* an invoice-import skeleton; optionally offer `Invoice` types as an alternate Try-it), and gloss `total_cmp`/descending at first use (J27, §3.7). Money-shaped motivation converts the unit's only project from homework into rehearsal.
9. **Banner the appendix honestly**: "Optional deeper versions of 4.1–4.6 — skip freely to Unit 5; the micro-lessons already covered this," and gloss `FRAG` at first appearance (J28, §3.9). Unannounced duplication after a "Pass all four → Unit 5" gate feels like being sent backwards.
10. **Correct the carry-cost factual claims that learners will trip over when they try the code**: `Cell` is not "Copy only" (F5), `Vec::new` const since 1.39 not 1.83-ish (F6), `select!` is not biased by default (F7), guards are not blanket-`!Send` (F3), and `thread::spawn` *can* capture `'static` references (F4). Each is a five-minute fix that prevents a "the lesson lied to me" moment — the most expensive kind for an anxious career-switcher.
