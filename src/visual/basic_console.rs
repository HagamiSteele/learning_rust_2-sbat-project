use crate::win::WindowEntry;

pub fn print_result_to_console(window_entries: Vec<WindowEntry>) {
    for entry in window_entries {
        let out_title = if let Some(app_name) = entry.title.app_name.as_deref() {
            format!("app: {app_name} name: {}", entry.title.window_name)
        } else {
            entry.title.window_name.clone()
        };
        println!("{out_title}");
    }
}
