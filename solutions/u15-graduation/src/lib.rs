//! Worked solutions for exercises/u15-graduation.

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

pub fn graduation_gates() -> [&'static str; 4] {
    [
        "published crate (crates.io page)",
        "capstone shipped (repo + demo)",
        "merged upstream PR (link)",
        "teach-back recorded (≥9/10 rubric)",
    ]
}
