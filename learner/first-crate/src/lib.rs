#![doc = include_str!("../README.md")]
//! `slugify` — publishable-crate starter (Unit 15 gate).
//! Lowercases, trims, and collapses runs of non-alphanumerics to `-`.
//! Publish path: fill the FILL fields in Cargo.toml, pass
//! `cargo publish --dry-run`, then `cargo publish` (see ../STARTER.md).

/// Turn arbitrary text into a URL-safe slug.
///
/// ```
/// # use slugify_starter::slugify;
/// assert_eq!(slugify("Hello, Rust World!"), "hello-rust-world");
/// assert_eq!(slugify("  --already--sluggy--  "), "already-sluggy");
/// assert_eq!(slugify("!!!"), "");
/// ```
pub fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_dash = true; // suppress leading dashes
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.extend(ch.to_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(slugify("Hello, Rust World!"), "hello-rust-world");
        assert_eq!(slugify(""), "");
        assert_eq!(slugify("One  Two\tThree"), "one-two-three");
    }
}
