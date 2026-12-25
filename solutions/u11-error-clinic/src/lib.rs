//! Worked solutions for exercises/u11-error-clinic.

pub struct Point {
    pub name: String,
    pub x: i32,
}

pub fn copy_out(p: &Point) -> (String, i32) {
    (p.name.clone(), p.x) // String clones; x:i32 copies out (Copy)
}

pub fn pick<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

pub fn push_bang(s: &mut String) {
    s.push('!');
}

pub fn first_len_then_push(v: &mut Vec<String>) -> usize {
    let n = v[0].len(); // copied usize out — borrow ends (the E0502 fix)
    v.push("c".to_string());
    n
}
