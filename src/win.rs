mod listener;
mod process;
mod window;

#[cfg(test)]
#[path = "win/tests/filter_bench.rs"]
mod tests;

pub use listener::listen;
pub use process::{ParsedTitle, WindowEntry, get_window_entries, list_monitors};
pub use window::{activate_second_window, show_window};
