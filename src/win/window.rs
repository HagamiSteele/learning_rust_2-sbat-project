use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow,
};

use crate::utils::WindowMatch;

pub fn show_window(hwnd: HWND) {
    // let is_minimized = unsafe { IsIconic(hwnd).as_bool() };
    // println!("match has minimized = {is_minimized:?}");
    // if is_minimized {
    //     unsafe {
    //         ShowWindow(hwnd, SW_RESTORE).as_bool();
    //     };
    // } else {
    // }
    unsafe { SetForegroundWindow(hwnd).as_bool() };
    unsafe { ShowWindow(hwnd, SW_RESTORE).as_bool() };
}

pub fn activate_second_window<'a>(matched_queries: &Vec<WindowMatch<'a>>) {
    if let Some(second) = matched_queries.get(1) {
        show_window(second.entry.hwnd);
    }
}
