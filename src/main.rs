use std::time::Instant;

use anyhow::Error;

mod ui;
mod utils;
mod win;

fn main_() -> windows::core::Result<()> {
    let open_windows = win::get_window_entries()?;
    // visual::print_result_to_console(&open_windows);
    // let matches_query = utils::match_searched(query, &open_windows);
    // let monitors = win::list_monitors();
    // utils::showcase(&matches_query, query);
    let _ = ui::start_overlay(open_windows);
    Ok(())
}

fn check_time<F>(function: F) -> windows::core::Result<()>
where
    F: FnOnce() -> windows::core::Result<()>,
{
    let start = Instant::now();
    let result = function();
    let elapsed = start.elapsed();

    println!("\nFunction took {elapsed:?}");
    result
}

fn main() -> windows::core::Result<()> {
    // let query: String = std::env::args().nth(1).unwrap_or_default();
    check_time(|| main_())
    // main_(&query)
}
