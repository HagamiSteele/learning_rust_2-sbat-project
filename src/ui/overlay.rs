use eframe::egui::{ViewportBuilder, Window};
use eframe::{NativeOptions, run_native};

use crate::win::WindowEntry;

struct Overlay {
    entries: Vec<WindowEntry>,
}
impl Overlay {
    fn new(entries: Vec<WindowEntry>) -> Self {
        Self { entries }
    }
}
impl eframe::App for Overlay {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        ui.heading(format!("Found {} windows", self.entries.len()));
        for entry in &self.entries {
            ui.label(&entry.title.search_title);
        }
    }
}

pub fn start_overlay(entries: Vec<WindowEntry>) -> eframe::Result<()> {
    let options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([650.0, 400.0])
            .with_transparent(true),
        ..Default::default()
    };
    let creator: eframe::AppCreator<'_> =
        Box::new(move |_creation_context: &eframe::CreationContext<'_>| {
            let app: Box<dyn eframe::App> = Box::new(Overlay::new(entries));
            Ok(app)
        });
    eframe::run_native("Slightly Better Alt-Tab", options, creator)
}
