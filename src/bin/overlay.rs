use learning_rust_2_sbat_project::{ui, win};

fn main() -> anyhow::Result<()> {
    let open_windows = win::get_window_entries()?;
    ui::start_overlay(open_windows)?;
    Ok(())
}
