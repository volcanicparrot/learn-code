//! TaskLedger — capstone starter (Unit 12/15).
//! v1 (done for you): std-only CLI, in-memory task list, unit-tested core.
//! Your ladder: v2 persist to a JSON file (serde, Unit 7.1) with typed
//! errors (thiserror, 7.2); v3 snapshot tests (insta, 7.8) + README table;
//! v4 publish-ready polish. See ../STARTER.md.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    pub tasks: Vec<Task>,
}

impl Ledger {
    pub fn add(&mut self, title: &str) -> usize {
        self.tasks.push(Task {
            title: title.to_string(),
            done: false,
        });
        self.tasks.len() - 1
    }

    /// Mark task `id` done. Returns false when `id` is out of range —
    /// a bad index is data, not a panic (Unit 11 error clinic).
    pub fn complete(&mut self, id: usize) -> bool {
        match self.tasks.get_mut(id) {
            Some(t) => {
                t.done = true;
                true
            }
            None => false,
        }
    }

    pub fn open_count(&self) -> usize {
        self.tasks.iter().filter(|t| !t.done).count()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut ledger = Ledger::default();
    match args.first().map(String::as_str) {
        Some("add") if args.len() > 1 => {
            let id = ledger.add(&args[1..].join(" "));
            println!("added #{id}");
        }
        Some("demo") => {
            ledger.add("finish Unit 1 checkpoint");
            ledger.add("build the capstone v1");
            ledger.complete(0);
            for (i, t) in ledger.tasks.iter().enumerate() {
                println!("[{}] #{i} {}", if t.done { "x" } else { " " }, t.title);
            }
            println!("open: {}", ledger.open_count());
        }
        _ => println!("usage: capstone add <title...> | capstone demo"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_complete_and_count() {
        let mut l = Ledger::default();
        let a = l.add("one");
        l.add("two");
        assert!(l.complete(a));
        assert!(!l.complete(99), "out-of-range id must not panic");
        assert_eq!(l.open_count(), 1);
    }
}
