use crate::utils::WindowMatch;
use crate::win::{WindowEntry, activate_second_window, show_window};

pub fn print_result_to_console<'a>(entries: impl IntoIterator<Item = &'a WindowEntry>) {
    for entry in entries {
        let title = if let Some(app_name) = entry.title.app_name.as_deref() {
            format!("app: {app_name} name: {}", entry.title.window_name)
        } else {
            entry.title.window_name.clone()
        };

        println!("{title}");
    }
}

pub fn showcase<'a>(matches_query: &Vec<WindowMatch<'a>>, query: &str) {
    let mut matched_windows: Vec<&WindowEntry> = vec![];
    for matched in matches_query {
        matched_windows.push(matched.entry)
    }
    println!("\nFiltered:");
    print_result_to_console(matched_windows.iter().copied());
    if !query.trim().is_empty() {
        match matches_query.first() {
            Some(best_match) => show_window(best_match.entry.hwnd),
            None => {}
        }
    } else {
        activate_second_window(matches_query)
    };
}
