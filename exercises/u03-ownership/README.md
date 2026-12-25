# Unit 3 Exercises — Ownership

```powershell
cargo test --manifest-path exercises/u03-ownership/Cargo.toml
```

Tasks: ① borrow-to-count twice, ② `&mut` push, ③ `iter_mut` shout-all,
④ the E0502 copy-out-then-clear pattern, ⑤ `longest<'a>`, ⑥ borrowed
first-word peek, ⑦ text stats (words/lines/chars), ⑧ let-else describe.

Pass bar: all tests green; each borrow error fixed by scope/copy-out/index
kind (say which fix you used per stub in your notes). Solutions:
`solutions/u03-ownership/`.
