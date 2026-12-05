use eframe::egui::{self, ViewportBuilder, Window};
use eframe::{NativeOptions, run_native};
use egui::{Align, Align2, FontId, Layout, Rect, TextEdit, UiBuilder, pos2, vec2};

use crate::utils::{WindowMatch, match_searched};
use crate::win::{WindowEntry, activate_second_window, show_window};

struct Overlay {
    pub entries: Vec<WindowEntry>,
    pub query: String,
    initial_search_focus_requested: bool,
}
impl Overlay {
    fn new(entries: Vec<WindowEntry>) -> Self {
        Self {
            entries,
            query: String::default(),
            initial_search_focus_requested: false,
        }
    }
}
impl eframe::App for Overlay {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        ui.painter().rect_filled(
            ui.max_rect(),
            eframe::egui::CornerRadius::ZERO,
            eframe::egui::Color32::from_black_alpha(170),
        );

        // ui.heading(format!("Found {} windows", self.entries.len()));
        // let available = ui.available_size();
        // ui.add_space(available.y * 0.30);

        // let left_gap = available.x * 0.10;
        // let list_width = available.x * 0.20;
        // ui.allocate_ui_with_layout(
        //     egui::vec2(left_gap + list_width, available.y * 0.4),
        //     egui::Layout::left_to_right(egui::Align::Min),
        //     |ui| {
        //         ui.add_space(left_gap);
        //         draw_window_list(ui, &self.entries)
        //     },
        // );

        let screen = ui.max_rect();

        let list_rect = Rect::from_min_size(
            pos2(
                screen.left() + screen.width() * 0.1,
                screen.top() + screen.height() * 0.3,
            ),
            vec2(screen.width() * 0.25, screen.height() * 0.5),
        );

        let search_rect = Rect::from_min_size(
            pos2(
                screen.left() + screen.width() * 0.25,
                screen.top() + screen.height() * 0.1,
            ),
            vec2(screen.width() * 0.45, 36.0),
        );

        let preview_rect = Rect::from_min_size(
            pos2(
                screen.left() + screen.width() * 0.25,
                screen.top() + screen.height() * 0.2,
            ),
            vec2(screen.width() * 0.45, screen.height() * 0.6),
        );

        let enter_pressed =
            ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));

        let response = ui.put(
            search_rect,
            TextEdit::singleline(&mut self.query)
                .hint_text("Search through windows")
                .font(FontId::proportional(16.0))
                .align(Align2::LEFT_CENTER),
        );

        if !self.initial_search_focus_requested {
            response.request_focus();
            self.initial_search_focus_requested = true
        }

        let matched = match_searched(&self.query, &self.entries);

        ui.scope_builder(
            UiBuilder::new()
                .max_rect(list_rect)
                .layout(Layout::top_down(Align::Min)),
            |ui| draw_window_list(ui, &self.entries),
        );

        if enter_pressed {
            if self.query.is_empty() {
                activate_second_window(&matched);
            } else {
                match matched.first() {
                    Some(best) => show_window(best.entry.hwnd),
                    None => {}
                }
            };
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

pub fn start_overlay(entries: Vec<WindowEntry>) -> eframe::Result<()> {
    let options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_fullscreen(true)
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

fn draw_window_list(ui: &mut egui::Ui, entries: &[WindowEntry]) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.vertical(|ui| {
            for entry in entries {
                egui::Frame::group(ui.style()).show(ui, |ui| ui.label(&entry.title.search_title));

                ui.add_space(4.0);
            }
        })
    });
}
