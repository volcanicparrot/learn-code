# Unit 11 — Closed-Book Quiz (10 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u11-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 11.1)

E0507 [MCQ · A★]**
`p: &Point`, `Point { name: String, x: i32 }`, `x` is `Copy`:
```text
let &Point { x, .. } = &p;
println!("{}", x + 1);
```
A. Compile error: `x` is `&i32`.
B. Compiles; `x` is the copied `i32`.
C. E0507: cannot move out of borrowed content.
D. Compiles only after adding `ref`.

## Q2 (lesson 11.2)

E0599 [Predict · A★]**
```text
fn count_bytes(r: &mut dyn std::io::Read) -> usize { r.bytes().count() }
fn main() {
    let mut data: &[u8] = b"abc";
    println!("{}", count_bytes(&mut data));
}
```
(No `use std::io::Read;` anywhere.) Does it compile? If not, give the first error. Then: does *only adding* `use std::io::Read;` (changing nothing else) fix it, and what does it print?

## Q3 (lesson 11.3)

E0106 [Fix · B]**
Fix the signature so it compiles: `fn pick(x: &str, y: &str) -> &str` (E0106).

## Q4 (lesson 11.4)

E0502/E0503/NLL [Write-3 · A]**
Setup: `let mut v = vec![1,2,3]; let m = &mut v;` Write ≤3 statements that push `4` via `m`, print `v` through `m`, and then print `v` itself — with no borrowck error.

## Q5 (lesson 11.5)

Mutability trio [MCQ · B]**
`fn bump(&self) { self.n += 1; }` errors E0594. With no interior mutability, the correct receiver is:
A. `&self` (already)
B. `&mut self`
C. `mut self`
D. `self` by value is the only option

## Q6 (lesson 11.6)

E0505 [Predict · B]**
```text
fn fixed2() {
    let s = String::from("hi");
    let r = &s;
    println!("{r}");
    let t = s;
    println!("{t}");
}
```
Exact stdout?

## Q7 (lesson 11.7)

E0658 [Fix · A★]**
Fix the bound: `fn future_bound<F: AsyncFn<Output = i32>>(_f: F) {}`. Give the stable spelling and name every error the original produces on 1.100.1.

## Q8 (lesson 11.8)

Arity & names [Write-3 · B]**
Write ≤3 lines that import the map type and build a `HashMap<&str, i32>` containing `"x" -> 1`, starting from the broken name `HashMapMissing`.

## Q9 (lesson 11.9)

E0107 [MCQ · B]**
`struct Wrap<T>(T);` then `let _w: Wrap<i32, String> = Wrap(1);` fails because:
A. `i32` needs a turbofish here.
B. The definition takes 1 generic parameter; 2 were supplied.
C. `String` is not `Copy`.
D. Generic arguments cannot be named in a type annotation.

## Q10 (lesson 11.10)

Clinic protocol [Predict · A]**
Run the lesson's `clinic` loop over `["42", "", "nope", "999999999999999999"]`. Exact stdout (4 lines)?

