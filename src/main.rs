use std::time::Instant;

mod visual;
mod win;

fn main_(query: &str) -> windows::core::Result<()> {
    let open_windows = win::get_window_entries()?;
    // visual::print_result_to_console(&open_windows);
    let matches_query = visual::match_searched(query, &open_windows);
    let mut matched_windows: Vec<&win::WindowEntry> = vec![];
    for matched in matches_query {
        matched_windows.push(matched.entry)
    }
    println!("\nFiltered:");
    visual::print_result_to_console(matched_windows.iter().copied());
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
    let query: String = std::env::args().nth(1).unwrap_or_default();
    check_time(|| main_(&query))
    // main_(&query)
}
