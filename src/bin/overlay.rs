use std::{io::Write, time::Instant};

use learning_rust_2_sbat_project::{ui, win};

fn main() -> anyhow::Result<()> {
    let enumeration_started_at = Instant::now();
    let open_windows = win::get_window_entries()?;
    let enumeration_time = enumeration_started_at.elapsed();
    let window_count = open_windows.len();

    let mut stdout = std::io::stdout().lock();
    writeln!(
        stdout,
        "OVERLAY_WINDOWS_READY windows={window_count} enumeration={enumeration_time:?}"
    )?;
    stdout.flush()?;
    drop(stdout);

    ui::start_overlay(open_windows)?;
    Ok(())
}
