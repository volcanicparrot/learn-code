use u15_graduation::*;

#[test]
fn slugs() {
    assert_eq!(slugify("Hello, Rust World!"), "hello-rust-world");
    assert_eq!(slugify("  --already--sluggy--  "), "already-sluggy");
    assert_eq!(slugify("!!!"), "");
    assert_eq!(slugify(""), "");
}

#[test]
fn gates_named() {
    let g = graduation_gates();
    assert_eq!(g.len(), 4);
    assert!(g[0].contains("crate"), "gate 1 = published crate");
    assert!(g[1].contains("capstone"), "gate 2 = capstone");
    assert!(g[2].contains("PR"), "gate 3 = merged PR");
    assert!(g[3].contains("teach"), "gate 4 = teach-back");
}
