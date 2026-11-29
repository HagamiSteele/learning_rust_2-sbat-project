mod process;

#[cfg(test)]
#[path = "win/tests/filter_bench.rs"]
mod tests;

pub use process::{ParsedTitle, WindowEntry, get_window_entries};
