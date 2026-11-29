use std::time::Instant;

mod visual;
mod win;

fn main_() -> windows::core::Result<()> {
    let open_windows = win::get_window_entries()?;
    visual::print_result_to_console(open_windows);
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
    check_time(main_)
    // main_()
}
