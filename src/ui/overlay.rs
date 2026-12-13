use eframe::egui::{self, ViewportBuilder, Window};
use eframe::{NativeOptions, run_native};
use egui::{Align, Align2, FontId, Key, Layout, Modifiers, Rect, TextEdit, UiBuilder, pos2, vec2};
use global_hotkey::hotkey;
use std::io::Write;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use crate::utils::{WindowMatch, match_searched};
use crate::win::{
    ParsedTitle, WindowEntry, activate_second_window, get_window_entries, show_window,
};

struct Overlay {
    open_requests: Receiver<()>,
    visible: bool,
    entries: Vec<WindowEntry>,
    query: String,
    initial_search_focus_requested: bool,
    reported_first_frame: bool,
}
impl Overlay {
    fn new(open_requests: Receiver<()>) -> Self {
        Self {
            open_requests,
            visible: false,
            entries: Vec::new(),
            query: String::new(),
            initial_search_focus_requested: false,
            reported_first_frame: false,
        }
    }
}
impl eframe::App for Overlay {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        let hotkey_pressed = match self.open_requests.try_recv() {
            Ok(()) if self.visible => true,
            Ok(()) => {
                match get_window_entries() {
                    Ok(entries) => self.entries = entries,
                    Err(error) => {
                        eprintln!("Could not enumerate windows: {error}");
                        return;
                    }
                }
                self.enable_overlay(ui.ctx());
                false // This F13 opened the overlay; don't select immediately.
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                eprintln!("Hotkey listener has stopped");
                return;
            }
        };

        if !self.visible {
            return;
        }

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

        let _preview_rect = Rect::from_min_size(
            pos2(
                screen.left() + screen.width() * 0.25,
                screen.top() + screen.height() * 0.2,
            ),
            vec2(screen.width() * 0.45, screen.height() * 0.6),
        );

        let activate_pressed = ui.input_mut(|input| {
            let enter = input.consume_key(Modifiers::NONE, Key::Enter);
            // let f13 = input.consume_key(Modifiers::NONE, Key::F13);
            enter || hotkey_pressed
        });

        let deactivate_pressed = ui.input_mut(|input| {
            let escape = input.consume_key(Modifiers::NONE, Key::Escape);
            escape
        });

        if deactivate_pressed {
            self.disable_overlay(ui.ctx());
            return;
        }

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
            |ui| draw_window_list(ui, &self.entries, &matched),
        );

        if activate_pressed {
            if self.query.is_empty() {
                activate_second_window(&matched);
            } else {
                match matched.first() {
                    Some(best) => show_window(best.entry.hwnd),
                    None => {}
                }
            };
            drop(matched);
            self.disable_overlay(ui.ctx());
            return;
        }
    }
}

impl Overlay {
    fn disable_overlay(&mut self, ctx: &egui::Context) {
        self.visible = false;
        self.initial_search_focus_requested = false;
        self.entries.clear();
        self.query.clear();
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }
    fn enable_overlay(&mut self, ctx: &egui::Context) {
        self.visible = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }
}

pub fn start_overlay() -> eframe::Result<()> {
    let options = NativeOptions {
        viewport: ViewportBuilder::default()
            // .with_fullscreen(true)
            .with_transparent(true)
            .with_visible(false),
        ..Default::default()
    };

    let creator: eframe::AppCreator<'_> = Box::new(move |cc: &eframe::CreationContext<'_>| {
        let (open_tx, open_rx) = channel();
        let repaint_ctx = cc.egui_ctx.clone();

        std::thread::spawn(move || {
            if let Err(error) = crate::win::listen(open_tx, repaint_ctx) {
                eprintln!("Hotkey listener failed: {error}")
            };
        });
        let app: Box<dyn eframe::App> = Box::new(Overlay::new(open_rx));
        Ok(app)
    });
    eframe::run_native("Slightly Better Alt-Tab", options, creator)
}

fn highlighted_title(
    ui: &egui::Ui,
    title: &str,
    matched_indices: Option<&[usize]>,
) -> egui::WidgetText {
    let Some(matched_indices) = matched_indices else {
        return egui::RichText::new(title).into();
    };
    let parts = title.chars().enumerate().map(|(index, ch)| {
        let part = egui::RichText::new(ch.to_string());
        if matched_indices.contains(&index) {
            part.strong()
        } else {
            part
        }
    });

    egui::WidgetText::concat(ui, parts)
}

struct VisualizedWindows<'a> {
    title: &'a ParsedTitle,
    matched_indices: Option<&'a [usize]>,
}

fn draw_window_list(ui: &mut egui::Ui, entries: &[WindowEntry], matches: &[WindowMatch]) {
    let mut entries_with_matches: Vec<VisualizedWindows> = Vec::new();
    let mut found: bool;
    for entry in entries {
        found = false;
        for window_match in matches {
            if entry.hwnd == window_match.entry.hwnd {
                entries_with_matches.push(VisualizedWindows {
                    title: &entry.title,
                    matched_indices: Some(&window_match.matched_indices),
                });
                found = true;
                break;
            }
        }
        if !found {
            entries_with_matches.push(VisualizedWindows {
                title: &entry.title,
                matched_indices: None,
            })
        }
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.vertical(|ui| {
            for entry in entries_with_matches {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    let title =
                        highlighted_title(ui, &entry.title.search_title, entry.matched_indices);
                    ui.label(title);
                });

                ui.add_space(4.0);
            }
        })
    });
}
