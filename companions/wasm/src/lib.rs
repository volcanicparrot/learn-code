//! Executed examples behind Unit 14.9 (wasm/Wasm-Bindgen shape).
//! Verified by compiling for `wasm32-unknown-unknown` and running the
//! generated glue under Node (`greet`/`add` called from JS).

use wasm_bindgen::prelude::*;

/// Callable from JavaScript: `greet("killywilly")` -> `"hello, killywilly"`.
#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("hello, {name}")
}

/// Callable from JavaScript: `add(2, 3)` -> `5`.
#[wasm_bindgen]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_side_logic_matches() {
        assert_eq!(greet("killywilly"), "hello, killywilly");
        assert_eq!(add(2, 3), 5);
    }
}
