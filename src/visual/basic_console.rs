use crate::win::WindowEntry;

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
