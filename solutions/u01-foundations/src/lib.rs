//! Worked solutions for exercises/u01-foundations. Check only after two
//! stuck attempts on a stub.

pub fn final_score() -> i64 {
    let mut coins: i64 = 10;
    coins += 5;
    let coins = coins * 2; // shadow: new box, same name
    coins
}

pub fn score_label(score: i64) -> &'static str {
    if score > 20 { "rich" } else { "poor" }
}

pub fn digits_string() -> String {
    let mut out = String::new();
    for i in 0..3 {
        out.push_str(&i.to_string());
    }
    out
}

pub fn break_value() -> i64 {
    let mut n = 0;
    loop {
        n += 1;
        if n == 3 {
            break n * 10;
        }
    }
}

pub fn parse_trim(s: &str) -> Option<u32> {
    s.trim().parse::<u32>().ok()
}

pub fn classify(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 | 3 => "low",
        4..=9 => "mid",
        n @ 10..=19 => {
            let _ = n; // @ binding demonstrated; value not needed beyond the arm
            "teens-ish"
        }
        x if x < 0 => "negative",
        _ => "other",
    }
}

pub fn safe_add_bytes(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}

pub fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.lines().count()
    }
}
