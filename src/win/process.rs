use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, HDC, HMONITOR, MONITORENUMPROC, MonitorFromWindow,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetShellWindow, GetWindowLongPtrW, GetWindowTextW, IsWindowVisible,
    WS_EX_TOOLWINDOW,
};
use windows::core::BOOL;

const EXCLUDED_TITLE: &str = "Windows Input Experience";

pub struct ParsedTitle {
    pub window_name: String,
    pub app_name: Option<String>,
    pub search_title: String,
}

impl ParsedTitle {
    pub fn new(window_name: String, app_name: Option<String>) -> Self {
        let search_title = match app_name.as_deref() {
            Some(app) => format!("{app} - {window_name}"),
            None => window_name.clone(),
        };
        Self {
            search_title: search_title,
            window_name,
            app_name,
        }
    }
}

pub struct WindowEntry {
    pub hwnd: HWND,
    pub title: ParsedTitle,
}

struct EnumContext {
    shell: HWND,
    entries: Vec<WindowEntry>,
}

pub fn get_window_entries() -> windows::core::Result<Vec<WindowEntry>> {
    let shell = unsafe { GetShellWindow() };
    let mut context = EnumContext {
        shell,
        entries: Vec::new(),
    };
    let context_ptr = &mut context as *mut EnumContext;
    unsafe {
        EnumWindows(Some(enum_window), LPARAM(context_ptr as isize))?;
    };
    Ok(context.entries)
}

pub unsafe extern "system" fn enum_window(hwnd: HWND, data: LPARAM) -> BOOL {
    let context = unsafe { &mut *(data.0 as *mut EnumContext) };

    if !is_relevant_window(hwnd, context.shell) {
        return BOOL(1);
    }
    let title: String = process_text(hwnd);
    if is_excluded_title(&title) || has_empty_title(&title) {
        return BOOL(1);
    }

    let parsed = parse_title(&title);
    // let out_title = if let Some(app_name) = parsed.app_name.as_deref() {
    //     format!("app: {app_name} name: {}", parsed.window_name)
    // } else {
    //     parsed.window_name.clone()
    // };
    // println!("{out_title}");
    context.entries.push(WindowEntry {
        hwnd,
        title: parsed,
    });
    BOOL(1)
}

pub struct MonitorEntry {
    pub hmonitor: HMONITOR,
    bounds: RECT,
}
struct MonitorEnumContext {
    entries: Vec<MonitorEntry>,
}

pub unsafe extern "system" fn visit_monitor(
    monitor: HMONITOR,
    _dc: HDC,
    monitor_rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let context = unsafe { &mut *(data.0 as *mut MonitorEnumContext) };
    let bounds = unsafe { *monitor_rect };
    context.entries.push(MonitorEntry {
        hmonitor: monitor,
        bounds,
    });
    println!("Found monitor: {monitor:?}");
    BOOL(1)
}

pub fn list_monitors() -> windows::core::Result<Vec<MonitorEntry>> {
    let mut context = MonitorEnumContext {
        entries: Vec::new(),
    };
    let context_ptr = &mut context as *mut MonitorEnumContext;
    unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(visit_monitor),
            LPARAM(context_ptr as isize),
        )
        .ok()?;
    }
    Ok(context.entries)
}

fn parse_title(title: &str) -> ParsedTitle {
    match title.rsplit_once(" - ") {
        Some((window_name, app_name)) => {
            ParsedTitle::new(window_name.to_owned(), Some(app_name.to_owned()))
        }
        None => ParsedTitle::new(title.to_owned(), None),
    }
}

pub(super) fn is_relevant_window(hwnd: HWND, shell: HWND) -> bool {
    if is_shell_window(hwnd, shell) {
        return false;
    }
    if !is_visible_window(hwnd) {
        return false;
    }
    if is_tool_window(hwnd) {
        return false;
    }
    return true;
}

pub(super) fn is_shell_window(hwnd: HWND, shell: HWND) -> bool {
    hwnd.0 as isize == shell.0 as isize
}

pub(super) fn is_visible_window(hwnd: HWND) -> bool {
    unsafe { IsWindowVisible(hwnd).as_bool() }
}

pub(super) fn is_tool_window(hwnd: HWND) -> bool {
    let ex_style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    ex_style & WS_EX_TOOLWINDOW.0 != 0
}

pub(super) fn process_text(hwnd: HWND) -> String {
    let mut buffer = [0u16; 512];
    let length = unsafe { GetWindowTextW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length as usize])
}

pub(super) fn has_empty_title(title: &str) -> bool {
    title.trim().is_empty()
}

pub(super) fn is_excluded_title(title: &str) -> bool {
    title == EXCLUDED_TITLE
}
