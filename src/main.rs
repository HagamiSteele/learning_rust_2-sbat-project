use windows::Win32::UI::Input::KeyboardAndMouse::{MOD_NOREPEAT, RegisterHotKey, VK_F13};

use std::time::Instant;

use anyhow::Error;

use crate::win::listen;

mod ui;
mod utils;
mod win;

fn main() -> anyhow::Result<()> {
    win::listen()?;
    Ok(())
}

// fn check_time<F>(function: F) -> anyhow::Result<()>
// where
//     F: FnOnce() -> anyhow::Result<()>,
//     F: FnOnce() -> windows::core::Result<()>,
// {
//     let start = Instant::now();
//     let result = function();
//     let elapsed = start.elapsed();

//     println!("\nFunction took {elapsed:?}");
//     result
// }

// fn main_() -> anyhow::Result<()> {
//     // let query: String = std::env::args().nth(1).unwrap_or_default();
//     check_time(|| main_())
//     // main_(&query)
// }
