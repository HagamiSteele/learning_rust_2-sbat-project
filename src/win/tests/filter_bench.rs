use std::hint::black_box;
use std::time::Instant;

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetShellWindow};
use windows::core::BOOL;

use super::process::{
    has_empty_title, is_excluded_title, is_relevant_window, is_shell_window, is_tool_window,
    is_visible_window, process_text,
};

const REPEATS: usize = 1_000;

#[test]
#[ignore = "manual Windows API filter benchmark"]
fn benchmark_window_filters() -> windows::core::Result<()> {
    let hwnds = collect_windows()?;
    if hwnds.is_empty() {
        println!("EnumWindows returned no windows.");
        return Ok(());
    }
    let count = hwnds.iter().count();
    println!("total hwnds = {count}");

    let shell = unsafe { GetShellWindow() };
    let shell_data = shell;

    measure_filter("not shell window", &hwnds, REPEATS, |hwnd| {
        !is_shell_window(*hwnd, shell_data)
    });
    measure_filter("visible window", &hwnds, REPEATS, |hwnd| {
        is_visible_window(*hwnd)
    });
    measure_filter("not tool window", &hwnds, REPEATS, |hwnd| {
        !is_tool_window(*hwnd)
    });
    measure_filter("combined is_relevant_window", &hwnds, REPEATS, |hwnd| {
        is_relevant_window(*hwnd, shell_data)
    });
    measure_filter("read and decode title", &hwnds, REPEATS, |hwnd| {
        black_box(process_text(*hwnd));
        true
    });

    let titles: Vec<String> = hwnds.iter().map(|hwnd| process_text(*hwnd)).collect();
    measure_filter("nonempty title check", &titles, REPEATS, |title| {
        has_empty_title(title)
    });
    measure_filter("excluded title check", &titles, REPEATS, |title| {
        !is_excluded_title(title)
    });
    measure_filter(
        "combined enum_window title checks",
        &titles,
        REPEATS,
        |title| has_empty_title(title) && !is_excluded_title(title),
    );
    measure_filter("read + nonempty-title check", &hwnds, REPEATS, |hwnd| {
        has_empty_title(&process_text(*hwnd))
    });

    measure_filter("read + excluded-title check", &hwnds, REPEATS, |hwnd| {
        !is_excluded_title(&process_text(*hwnd))
    });

    measure_filter(
        "enum_window title logic (single read)",
        &hwnds,
        REPEATS,
        |hwnd| {
            let title = process_text(*hwnd);
            has_empty_title(&title) && !is_excluded_title(&title)
        },
    );

    Ok(())
}

unsafe extern "system" fn collect_window(hwnd: HWND, data: LPARAM) -> BOOL {
    let hwnds = unsafe { &mut *(data.0 as *mut Vec<HWND>) };
    hwnds.push(hwnd);
    BOOL(1)
}

fn collect_windows() -> windows::core::Result<Vec<HWND>> {
    let mut hwnds = Vec::new();
    let context = &mut hwnds as *mut Vec<HWND>;

    unsafe {
        EnumWindows(Some(collect_window), LPARAM(context as isize))?;
    }

    Ok(hwnds)
}

fn measure_filter<T>(name: &str, items: &[T], repeats: usize, mut keep: impl FnMut(&T) -> bool) {
    let calls = items.len() * repeats;
    if calls == 0 {
        return;
    }

    let mut kept = 0;
    let start = Instant::now();

    for _ in 0..repeats {
        for item in items {
            if black_box(keep(black_box(item))) {
                kept += 1;
            }
        }
    }

    let elapsed = start.elapsed();
    println!("");
    println!(
        "{name}: {calls} checks in {elapsed:?} ({:.2} ns/check), {} kept per pass",
        elapsed.as_secs_f64() * 1_000_000_000.0 / calls as f64,
        kept / repeats,
    );
}
