//! pdf_gui — Windows-first PDF viewer/editor shell.
//!
//! The GUI keeps PDF parsing/rendering/export in pdf_core and focuses on
//! interaction: open, navigate, zoom, text annotations, and Save As.
#![windows_subsystem = "windows"]

mod i18n;

use eframe::egui;
use i18n::{Locale, Translations};
use pdf_core::{
    coords, EditObject, PageInfo, PdfColor, PdfDocument, PdfError, PdfRect, TextAnnotation,
};
use std::path::{Path, PathBuf};

const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 4.0;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 820.0])
            .with_min_inner_size([900.0, 620.0])
            .with_title("PDF Reader"),
        ..Default::default()
    };

    eframe::run_native(
        "PDF Reader",
        options,
        Box::new(|cc| {
            install_cjk_fonts(&cc.egui_ctx);
            configure_style(&cc.egui_ctx);
            Box::new(PdfApp::default())
        }),
    )
}

struct PdfApp {
    translations: Translations,
    pdf: Option<PdfDocument>,
    current_page: usize,
    zoom: f32,
    texture: Option<egui::TextureHandle>,
    last_path: String,
    status: String,
    error: Option<String>,
    adding_text: bool,
    pending_text: String,
    pending_pos: Option<egui::Vec2>,
    editing_id: Option<u64>,
    editing_text: String,
    selected_id: Option<u64>,
    show_save_as: bool,
    save_as_path: String,
    pan_offset: egui::Vec2,
    show_print_preview: bool,
    print_page_range: String,
    show_password_dialog: bool,
    password_input: String,
    password_error: bool,
}

impl Default for PdfApp {
    fn default() -> Self {
        Self {
            translations: Translations::new(Locale::ZhTw),
            pdf: None,
            current_page: 0,
            zoom: 1.0,
            texture: None,
            last_path: String::new(),
            status: Translations::new(Locale::ZhTw)
                .tr("Open a PDF to begin.")
                .to_string(),
            error: None,
            adding_text: false,
            pending_text: String::new(),
            pending_pos: None,
            editing_id: None,
            editing_text: String::new(),
            selected_id: None,
            show_save_as: false,
            save_as_path: String::new(),
            pan_offset: egui::Vec2::ZERO,
            show_print_preview: false,
            print_page_range: String::new(),
            show_password_dialog: false,
            password_input: String::new(),
            password_error: false,
        }
    }
}

impl eframe::App for PdfApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dropped_files(ctx);
        self.handle_shortcuts(ctx);
        self.show_top_bar(ctx);
        self.show_tool_panel(ctx);
        self.show_annotation_panel(ctx);
        self.show_canvas(ctx);
        self.show_text_dialog(ctx);
        self.show_edit_dialog(ctx);
        self.show_save_as_dialog(ctx);
        self.show_print_preview_dialog(ctx);
        self.show_password_dialog(ctx);
    }
}

impl PdfApp {
    fn t(&self, key: &'static str) -> &str {
        self.translations.tr(key)
    }

    fn show_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_bar")
            .frame(egui::Frame::none().fill(egui::Color32::from_rgb(31, 36, 44)))
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.heading(
                        egui::RichText::new(self.t("PDF Reader")).color(egui::Color32::WHITE),
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new(self.t("Windows PDF viewer/editor"))
                            .color(egui::Color32::from_rgb(190, 198, 210)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(self.t("Save As")).clicked() {
                            self.prepare_save_as();
                        }
                        if ui.button(self.t("Print")).clicked() {
                            self.print_document();
                        }
                        if ui.button(self.t("Open")).clicked() {
                            self.open_dialog(ctx);
                        }
                    });
                });
                ui.add_space(8.0);
            });
    }

    fn show_tool_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("tools")
            .resizable(false)
            .exact_width(260.0)
            .frame(panel_frame())
            .show(ctx, |ui| {
                ui.heading(self.t("Tools"));
                ui.add_space(8.0);

                ui.label(self.t("PDF path"));
                ui.add(
                    egui::TextEdit::singleline(&mut self.last_path)
                        .hint_text("D:\\docs\\sample.pdf")
                        .desired_width(f32::INFINITY),
                );

                ui.horizontal(|ui| {
                    if ui.button(self.t("Browse")).clicked() {
                        self.open_dialog(ctx);
                    }
                    if ui.button(self.t("Load")).clicked() {
                        self.load_pdf(ctx);
                    }
                    if ui.button(self.t("Reload")).clicked() {
                        self.render_current_page(ctx);
                    }
                });

                ui.separator();
                self.page_controls(ui, ctx);
                ui.separator();
                self.zoom_controls(ui, ctx);
                ui.separator();
                self.edit_controls(ui, ctx);
                ui.separator();

                if let Some(pdf) = &self.pdf {
                    ui.label(format!("{} {}", self.t("Pages:"), pdf.page_count()));
                    if let Some(info) = pdf.get_page_info(self.current_page) {
                        ui.label(format!(
                            "{} {:.0} x {:.0} {}",
                            self.t("Page size:"),
                            info.width_pt,
                            info.height_pt,
                            self.t("pt")
                        ));
                    }
                }

                ui.add_space(8.0);
                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(210, 73, 73), err);
                } else {
                    ui.colored_label(egui::Color32::from_rgb(78, 122, 91), &self.status);
                }
            });
    }

    fn show_annotation_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("annotations")
            .resizable(false)
            .exact_width(280.0)
            .frame(panel_frame())
            .show(ctx, |ui| {
                ui.heading(self.t("Annotations"));
                ui.add_space(8.0);

                let Some(pdf) = &self.pdf else {
                    ui.label(self.t("No PDF loaded."));
                    return;
                };

                let Some(page_edit) = pdf.edit_layer.get_page(self.current_page) else {
                    ui.label(self.t("No annotations on this page."));
                    return;
                };

                if page_edit.objects.is_empty() {
                    ui.label(self.t("No annotations on this page."));
                    return;
                }

                let edit_label = self.t("Edit").to_string();
                let delete_label = self.t("Delete").to_string();
                let mut delete_id = None;
                for obj in &page_edit.objects {
                    if let EditObject::Text(ann) = obj {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.label(egui::RichText::new(&ann.text).strong());
                            ui.label(format!("x {:.0}, y {:.0}", ann.rect.x, ann.rect.y));
                            ui.horizontal(|ui| {
                                if ui.small_button(&edit_label).clicked() {
                                    self.editing_id = Some(ann.id);
                                    self.editing_text = ann.text.clone();
                                }
                                if ui.small_button(&delete_label).clicked() {
                                    delete_id = Some(ann.id);
                                }
                            });
                        });
                        ui.add_space(6.0);
                    }
                }

                if let Some(id) = delete_id {
                    if let Some(pdf) = &mut self.pdf {
                        pdf.edit_layer.remove_object(self.current_page, id);
                    }
                }
            });
    }

    fn show_canvas(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(egui::Color32::from_rgb(219, 224, 231)))
            .show(ctx, |ui| {
                if self.texture.is_none() {
                    self.empty_state(ui);
                    return;
                }

                let available = ui.available_size();
                let (response, painter) =
                    ui.allocate_painter(available, egui::Sense::click_and_drag());
                let canvas_rect = response.rect;

                // Mouse wheel zoom
                let scroll_delta = ctx.input(|i| i.raw_scroll_delta.y);
                if scroll_delta.abs() > 0.0 {
                    let factor = if scroll_delta > 0.0 { 1.1 } else { 0.9 };
                    self.set_zoom(ctx, self.zoom * factor);
                }

                // Pan with left drag (when not adding text and no annotation selected)
                if !self.adding_text && self.selected_id.is_none() && response.dragged() {
                    self.pan_offset += response.drag_delta();
                }

                // Draw page with pan offset
                let texture = self.texture.as_ref().expect("checked above");
                let size = texture.size_vec2();
                let image_center = canvas_rect.center() + self.pan_offset;
                let image_rect = egui::Rect::from_center_size(image_center, size);

                // Draw white background with shadow
                egui::Frame::none()
                    .fill(egui::Color32::WHITE)
                    .stroke(egui::Stroke::new(
                        1.0,
                        egui::Color32::from_rgb(185, 192, 203),
                    ))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::vec2(0.0, 8.0),
                        blur: 18.0,
                        spread: 0.0,
                        color: egui::Color32::from_rgba_unmultiplied(25, 31, 38, 55),
                    })
                    .show(ui, |ui| {
                        ui.allocate_ui(size, |ui| {
                            ui.image((texture.id(), size));
                        });
                    });

                // Paint the image manually at the correct position
                painter.image(
                    texture.id(),
                    image_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );

                // Draw annotations
                self.draw_annotations_on_painter(&painter, image_rect);

                // Handle clicks for annotations
                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if image_rect.contains(pos) {
                            let local = pos - image_rect.min;
                            if self.adding_text {
                                self.pending_pos = Some(local);
                            } else {
                                self.select_annotation_at(local, image_rect);
                            }
                        }
                    }
                }

                // Handle drag for moving annotations
                if response.dragged() && !self.adding_text {
                    if let Some(sel_id) = self.selected_id {
                        let delta = response.drag_delta();
                        let dx_pdf = delta.x / self.zoom;
                        let dy_pdf = -delta.y / self.zoom;
                        if let Some(pdf) = &mut self.pdf {
                            pdf.edit_layer
                                .move_object(self.current_page, sel_id, dx_pdf, dy_pdf);
                        }
                    }
                }
            });
    }

    fn page_controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(self.t("Page"));
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.current_page > 0, egui::Button::new(self.t("Prev")))
                .clicked()
            {
                self.current_page -= 1;
                self.render_current_page(ctx);
            }

            let page_count = self.pdf.as_ref().map_or(0, PdfDocument::page_count);
            ui.label(format!(
                "{} / {}",
                self.current_page.saturating_add(1),
                page_count.max(1)
            ));

            let can_next = self
                .pdf
                .as_ref()
                .is_some_and(|pdf| self.current_page + 1 < pdf.page_count());
            if ui
                .add_enabled(can_next, egui::Button::new(self.t("Next")))
                .clicked()
            {
                self.current_page += 1;
                self.render_current_page(ctx);
            }
        });
    }

    fn zoom_controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(self.t("Zoom"));
        ui.horizontal(|ui| {
            if ui.button("-").clicked() {
                self.set_zoom(ctx, self.zoom * 0.8);
            }
            ui.label(format!("{:.0}%", self.zoom * 100.0));
            if ui.button("+").clicked() {
                self.set_zoom(ctx, self.zoom * 1.25);
            }
            if ui.button(self.t("100%")).clicked() {
                self.set_zoom(ctx, 1.0);
            }
        });
        let mut zoom_percent = self.zoom * 100.0;
        if ui
            .add(egui::Slider::new(&mut zoom_percent, 25.0..=400.0).show_value(false))
            .changed()
        {
            self.set_zoom(ctx, zoom_percent / 100.0);
        }
    }

    fn edit_controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(self.t("Edit"));
        if ui
            .selectable_label(self.adding_text, self.t("Text annotation"))
            .clicked()
        {
            self.adding_text = !self.adding_text;
            self.pending_text.clear();
            self.pending_pos = None;
        }
        ui.horizontal(|ui| {
            if ui.button(self.t("Undo")).clicked() {
                if let Some(pdf) = &mut self.pdf {
                    pdf.undo();
                }
            }
            if ui.button(self.t("Redo")).clicked() {
                if let Some(pdf) = &mut self.pdf {
                    pdf.redo();
                }
            }
        });
        if ui.button(self.t("Save As...")).clicked() {
            self.prepare_save_as();
        }

        if self.adding_text {
            ui.colored_label(
                egui::Color32::from_rgb(54, 91, 145),
                self.t("Click the page, then enter text."),
            );
        }

        if ui.button(self.t("Refresh page")).clicked() {
            self.render_current_page(ctx);
        }
    }

    fn select_annotation_at(&mut self, local_pos: egui::Vec2, image_rect: egui::Rect) {
        let Some(pdf) = &self.pdf else {
            self.selected_id = None;
            return;
        };
        let Some(page_info) = pdf.get_page_info(self.current_page) else {
            self.selected_id = None;
            return;
        };
        let Some(page_edit) = pdf.edit_layer.get_page(self.current_page) else {
            self.selected_id = None;
            return;
        };

        let pos = egui::pos2(local_pos.x, local_pos.y);
        for obj in &page_edit.objects {
            if let EditObject::Text(ann) = obj {
                let screen_rect = self.annotation_screen_rect(ann, &page_info, image_rect);
                if screen_rect.contains(pos) {
                    self.selected_id = Some(ann.id);
                    return;
                }
            }
        }
        self.selected_id = None;
    }

    fn annotation_screen_rect(
        &self,
        ann: &TextAnnotation,
        page_info: &PageInfo,
        image_rect: egui::Rect,
    ) -> egui::Rect {
        let (screen_x, screen_y) = coords::pdf_point_to_screen(
            ann.rect.x,
            ann.rect.y + ann.rect.height,
            page_info.height_pt,
            self.zoom,
        );
        let origin = image_rect.min + egui::Vec2::new(screen_x, screen_y);
        egui::Rect::from_min_size(
            origin - egui::vec2(4.0, ann.rect.height * self.zoom),
            egui::vec2(
                ann.rect.width * self.zoom + 8.0,
                ann.rect.height * self.zoom,
            ),
        )
    }

    fn draw_annotations_on_painter(&self, painter: &egui::Painter, image_rect: egui::Rect) {
        let Some(pdf) = &self.pdf else {
            return;
        };
        let Some(page_info) = pdf.get_page_info(self.current_page) else {
            return;
        };
        let Some(page_edit) = pdf.edit_layer.get_page(self.current_page) else {
            return;
        };

        for obj in &page_edit.objects {
            if let EditObject::Text(ann) = obj {
                let (screen_x, screen_y) = coords::pdf_point_to_screen(
                    ann.rect.x,
                    ann.rect.y + ann.rect.height,
                    page_info.height_pt,
                    self.zoom,
                );
                let pos = image_rect.min + egui::Vec2::new(screen_x, screen_y);
                let color = egui::Color32::from_rgb(ann.color.r, ann.color.g, ann.color.b);
                let font_size = (ann.font_size_pt * self.zoom).clamp(10.0, 72.0);
                let width = ann.rect.width * self.zoom;
                let height = ann.rect.height * self.zoom;

                let is_selected = self.selected_id == Some(ann.id);

                let bg_color = if is_selected {
                    egui::Color32::from_rgba_unmultiplied(150, 200, 255, 140)
                } else {
                    egui::Color32::from_rgba_unmultiplied(255, 246, 174, 110)
                };

                painter.rect_filled(
                    egui::Rect::from_min_size(
                        pos - egui::vec2(4.0, height),
                        egui::vec2(width, height),
                    ),
                    2.0,
                    bg_color,
                );

                if is_selected {
                    painter.rect_stroke(
                        egui::Rect::from_min_size(
                            pos - egui::vec2(4.0, height),
                            egui::vec2(width, height),
                        ),
                        2.0,
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(42, 106, 196)),
                    );
                }

                painter.text(
                    pos,
                    egui::Align2::LEFT_BOTTOM,
                    &ann.text,
                    egui::FontId::proportional(font_size),
                    color,
                );
            }
        }
    }

    fn show_text_dialog(&mut self, ctx: &egui::Context) {
        if !self.adding_text {
            return;
        }

        egui::Window::new(self.t("Text annotation"))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(self.t("Text"));
                ui.add(
                    egui::TextEdit::multiline(&mut self.pending_text)
                        .desired_rows(3)
                        .desired_width(320.0),
                );

                if self.pending_pos.is_none() {
                    ui.colored_label(
                        egui::Color32::GRAY,
                        self.t("Click the PDF page to choose a position."),
                    );
                }

                ui.horizontal(|ui| {
                    let can_add = self.pdf.is_some() && !self.pending_text.trim().is_empty();
                    if ui
                        .add_enabled(can_add, egui::Button::new(self.t("Add")))
                        .clicked()
                    {
                        self.add_pending_text();
                    }
                    if ui.button(self.t("Cancel")).clicked() {
                        self.adding_text = false;
                        self.pending_text.clear();
                        self.pending_pos = None;
                    }
                });
            });
    }

    fn show_edit_dialog(&mut self, ctx: &egui::Context) {
        let Some(id) = self.editing_id else {
            return;
        };

        egui::Window::new(self.t("Edit annotation"))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.editing_text)
                        .desired_rows(3)
                        .desired_width(320.0),
                );
                ui.horizontal(|ui| {
                    if ui.button(self.t("Save")).clicked() {
                        if let Some(pdf) = &mut self.pdf {
                            pdf.edit_layer.update_text(
                                self.current_page,
                                id,
                                self.editing_text.clone(),
                            );
                        }
                        self.editing_id = None;
                        self.editing_text.clear();
                    }
                    if ui.button(self.t("Cancel")).clicked() {
                        self.editing_id = None;
                        self.editing_text.clear();
                    }
                });
            });
    }

    fn show_save_as_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_save_as {
            return;
        }

        egui::Window::new(self.t("Save As"))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(self.t("Output PDF"));
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.save_as_path).desired_width(360.0));
                    if ui.button(self.t("Browse")).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("PDF", &["pdf"])
                            .set_file_name("annotated.pdf")
                            .save_file()
                        {
                            self.save_as_path = path.display().to_string();
                        }
                    }
                });

                ui.horizontal(|ui| {
                    let can_save = self.pdf.is_some() && !self.save_as_path.trim().is_empty();
                    if ui
                        .add_enabled(can_save, egui::Button::new(self.t("Save")))
                        .clicked()
                    {
                        self.save_as();
                    }
                    if ui.button(self.t("Cancel")).clicked() {
                        self.show_save_as = false;
                    }
                });
            });
    }

    fn show_print_preview_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_print_preview {
            return;
        }

        egui::Window::new(self.t("Print Preview"))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                let page_count = self.pdf.as_ref().map_or(0, PdfDocument::page_count);
                ui.label(format!("{}: {}", self.t("Total pages"), page_count));
                ui.add_space(8.0);

                let all_pages_label = self.t("All pages").to_string();
                let current_page_label = self.t("Current page").to_string();
                let custom_label = self.t("Custom:").to_string();
                let current_page_num = self.current_page + 1;

                ui.label(self.t("Page range"));
                ui.horizontal(|ui| {
                    ui.radio_value(
                        &mut self.print_page_range,
                        format!("1-{}", page_count),
                        all_pages_label,
                    );
                });
                ui.horizontal(|ui| {
                    ui.radio_value(
                        &mut self.print_page_range,
                        format!("{}", current_page_num),
                        current_page_label,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label(custom_label);
                    ui.text_edit_singleline(&mut self.print_page_range);
                });

                ui.add_space(12.0);

                // Preview thumbnail
                if let Some(texture) = &self.texture {
                    let size = texture.size_vec2();
                    let preview_size = egui::vec2(size.x * 0.3, size.y * 0.3);
                    ui.horizontal(|ui| {
                        ui.image((texture.id(), preview_size));
                        ui.vertical(|ui| {
                            ui.label(format!("{}: {}", self.t("Current page"), current_page_num));
                            ui.label(format!("{}: {:.0}%", self.t("Zoom"), self.zoom * 100.0));
                        });
                    });
                }

                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    if ui.button(self.t("Print")).clicked() {
                        self.execute_print();
                    }
                    if ui.button(self.t("Cancel")).clicked() {
                        self.show_print_preview = false;
                    }
                });
            });
    }

    fn show_password_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_password_dialog {
            return;
        }

        let mut submit = false;
        let mut cancel = false;

        egui::Window::new(self.t("Password Required"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(self.t("This PDF is password-protected."));
                ui.add_space(8.0);

                if self.password_error {
                    ui.colored_label(
                        egui::Color32::from_rgb(210, 73, 73),
                        self.t("Incorrect password. Please try again."),
                    );
                    ui.add_space(4.0);
                }

                ui.label(self.t("Password"));
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.password_input)
                        .password(true)
                        .desired_width(280.0),
                );

                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit = true;
                }

                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    if ui.button(self.t("Open")).clicked() {
                        submit = true;
                    }
                    if ui.button(self.t("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });

        if submit {
            self.load_pdf_with_password(ctx);
        }
        if cancel {
            self.show_password_dialog = false;
            self.password_input.clear();
            self.password_error = false;
        }
    }

    fn empty_state(&self, ui: &mut egui::Ui) {
        ui.vertical_centered_justified(|ui| {
            ui.add_space(170.0);
            ui.heading(self.t("Open a PDF"));
            ui.label(self.t("Use Browse or paste a file path on the left."));
            ui.label("中文、日文、韓文顯示由 Pdfium 與 Windows 字型 fallback 處理。");
        });
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let mut page_delta = 0isize;
        let mut zoom_factor = 1.0f32;
        let mut open = false;
        let mut save = false;
        let mut print = false;
        let mut undo = false;
        let mut redo = false;
        let mut delete_selected = false;

        ctx.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::PageUp) {
                page_delta = -1;
            }
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::PageDown) {
                page_delta = 1;
            }
            if i.modifiers.command && i.key_pressed(egui::Key::O) {
                open = true;
            }
            if i.modifiers.command && i.key_pressed(egui::Key::S) {
                save = true;
            }
            if i.modifiers.command && i.key_pressed(egui::Key::P) {
                print = true;
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Z) {
                undo = true;
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Y) {
                redo = true;
            }
            if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                zoom_factor = 1.15;
            }
            if i.key_pressed(egui::Key::Minus) {
                zoom_factor = 0.87;
            }
            if i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace) {
                delete_selected = true;
            }
        });

        if open {
            self.open_dialog(ctx);
        }
        if save {
            self.prepare_save_as();
        }
        if print {
            self.print_document();
        }
        if delete_selected {
            if let Some(id) = self.selected_id {
                if let Some(pdf) = &mut self.pdf {
                    pdf.edit_layer.remove_object(self.current_page, id);
                }
                self.selected_id = None;
            }
        }
        if undo {
            if let Some(pdf) = &mut self.pdf {
                pdf.undo();
            }
            self.selected_id = None;
        }
        if redo {
            if let Some(pdf) = &mut self.pdf {
                pdf.redo();
            }
            self.selected_id = None;
        }
        if page_delta < 0 && self.current_page > 0 {
            self.selected_id = None;
            self.current_page -= 1;
            self.render_current_page(ctx);
        } else if page_delta > 0
            && self
                .pdf
                .as_ref()
                .is_some_and(|pdf| self.current_page + 1 < pdf.page_count())
        {
            self.current_page += 1;
            self.selected_id = None;
            self.render_current_page(ctx);
        }
        if (zoom_factor - 1.0).abs() > f32::EPSILON {
            self.set_zoom(ctx, self.zoom * zoom_factor);
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = &file.path {
                if path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
                {
                    self.last_path = path.display().to_string();
                    self.load_pdf(ctx);
                    return;
                }
            }
        }
    }

    fn open_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .pick_file()
        {
            self.last_path = path.display().to_string();
            self.load_pdf(ctx);
        }
    }

    fn load_pdf(&mut self, ctx: &egui::Context) {
        self.error = None;
        self.texture = None;

        if self.last_path.trim().is_empty() {
            self.error = Some(self.t("Choose a PDF file first.").to_string());
            return;
        }

        match PdfDocument::open(self.last_path.trim()) {
            Ok(pdf) => {
                self.pdf = Some(pdf);
                self.current_page = 0;
                self.zoom = 1.0;
                self.pan_offset = egui::Vec2::ZERO;
                self.status = self.t("PDF loaded.").to_string();
                self.render_current_page(ctx);
            }
            Err(PdfError::PasswordRequired) | Err(PdfError::IncorrectPassword) => {
                self.pdf = None;
                self.show_password_dialog = true;
                self.password_input.clear();
                self.password_error = matches!(
                    PdfDocument::open(self.last_path.trim()),
                    Err(PdfError::IncorrectPassword)
                );
            }
            Err(e) => {
                self.pdf = None;
                self.error = Some(format!("{} {e}", self.t("Load failed:")));
            }
        }
    }

    fn load_pdf_with_password(&mut self, ctx: &egui::Context) {
        self.error = None;
        self.texture = None;

        let password = self.password_input.clone();
        match PdfDocument::open_with_password(self.last_path.trim(), Some(&password)) {
            Ok(pdf) => {
                self.pdf = Some(pdf);
                self.current_page = 0;
                self.zoom = 1.0;
                self.pan_offset = egui::Vec2::ZERO;
                self.status = self.t("PDF loaded.").to_string();
                self.show_password_dialog = false;
                self.password_input.clear();
                self.password_error = false;
                self.render_current_page(ctx);
            }
            Err(PdfError::IncorrectPassword) => {
                self.password_error = true;
                self.password_input.clear();
            }
            Err(e) => {
                self.show_password_dialog = false;
                self.password_input.clear();
                self.error = Some(format!("{} {e}", self.t("Load failed:")));
            }
        }
    }

    fn render_current_page(&mut self, ctx: &egui::Context) {
        let Some(pdf) = &self.pdf else {
            return;
        };

        match pdf.render_page(self.current_page, self.zoom) {
            Ok(rendered) => {
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [rendered.width_px as usize, rendered.height_px as usize],
                    &rendered.rgba,
                );
                self.texture =
                    Some(ctx.load_texture("pdf-page", image, egui::TextureOptions::LINEAR));
                self.error = None;
                self.status = format!("{} {}.", self.t("Rendered page"), self.current_page + 1);
            }
            Err(e) => {
                self.texture = None;
                self.error = Some(format!("{e}"));
            }
        }
    }

    fn set_zoom(&mut self, ctx: &egui::Context, zoom: f32) {
        self.zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        self.render_current_page(ctx);
    }

    fn add_pending_text(&mut self) {
        let Some(pdf) = &mut self.pdf else {
            return;
        };
        let Some(page_info) = pdf.get_page_info(self.current_page) else {
            return;
        };

        let (pdf_x, pdf_y) = if let Some(pos) = self.pending_pos {
            coords::screen_point_to_pdf(pos.x, pos.y, page_info.height_pt, self.zoom)
        } else {
            (48.0, page_info.height_pt - 72.0)
        };

        let text = self.pending_text.trim().to_string();
        let rect = PdfRect {
            x: pdf_x,
            y: pdf_y - 24.0,
            width: 220.0,
            height: 28.0,
        };
        pdf.edit_layer.for_page(self.current_page).add_text(
            text,
            rect,
            14.0,
            PdfColor {
                r: 32,
                g: 36,
                b: 43,
            },
        );

        self.adding_text = false;
        self.pending_text.clear();
        self.pending_pos = None;
        self.status = self.t("Annotation added.").to_string();
    }

    fn prepare_save_as(&mut self) {
        if self.pdf.is_none() {
            self.error = Some(self.t("Open a PDF before saving.").to_string());
            return;
        }

        self.save_as_path = suggested_output_path(&self.last_path);
        self.show_save_as = true;
    }

    fn save_as(&mut self) {
        let Some(pdf) = &self.pdf else {
            return;
        };

        match pdf.save_with_annotations(self.save_as_path.trim()) {
            Ok(()) => {
                self.show_save_as = false;
                self.error = None;
                self.status = format!("{} {}", self.t("Saved to"), self.save_as_path);
            }
            Err(e) => {
                self.error = Some(format!("{} {e}", self.t("Save failed:")));
            }
        }
    }

    fn print_document(&mut self) {
        if self.pdf.is_none() {
            self.error = Some(self.t("Open a PDF before saving.").to_string());
            return;
        }
        if self.last_path.trim().is_empty() {
            self.error = Some(self.t("Choose a PDF file first.").to_string());
            return;
        }

        let page_count = self.pdf.as_ref().map_or(0, PdfDocument::page_count);
        self.print_page_range = format!("1-{}", page_count.max(1));
        self.show_print_preview = true;
    }

    fn execute_print(&mut self) {
        let Some(pdf) = &self.pdf else {
            return;
        };

        let temp_dir = std::env::temp_dir();
        let print_path = temp_dir.join("pdf_reader_print_output.pdf");

        match pdf.save_with_annotations(print_path.to_str().unwrap_or("")) {
            Ok(()) => match shell_print(print_path.to_str().unwrap_or("")) {
                Ok(()) => {
                    self.error = None;
                    self.status = self.t("Printing...").to_string();
                    self.show_print_preview = false;
                }
                Err(e) => {
                    self.error = Some(format!("{} {e}", self.t("Print failed:")));
                }
            },
            Err(e) => {
                self.error = Some(format!("{} {e}", self.t("Print failed:")));
            }
        }
    }
}

fn panel_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(246, 248, 251))
        .inner_margin(egui::Margin::same(14.0))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgb(215, 220, 228),
        ))
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(52, 91, 150);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(225, 232, 242);
    style.visuals.selection.bg_fill = egui::Color32::from_rgb(62, 103, 166);
    ctx.set_style(style);
}

fn install_cjk_fonts(ctx: &egui::Context) {
    let Some((name, data)) = load_first_existing_font() else {
        return;
    };

    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert(name.clone(), egui::FontData::from_owned(data));
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, name.clone());
    }
    ctx.set_fonts(fonts);
}

fn load_first_existing_font() -> Option<(String, Vec<u8>)> {
    let candidates = [
        ("Microsoft JhengHei", r"C:\Windows\Fonts\msjh.ttc"),
        ("Microsoft YaHei", r"C:\Windows\Fonts\msyh.ttc"),
        ("Yu Gothic", r"C:\Windows\Fonts\YuGothR.ttc"),
        ("MS Gothic", r"C:\Windows\Fonts\msgothic.ttc"),
        ("MingLiU", r"C:\Windows\Fonts\mingliu.ttc"),
    ];

    candidates.iter().find_map(|(name, path)| {
        std::fs::read(path)
            .ok()
            .map(|data| ((*name).to_string(), data))
    })
}

fn suggested_output_path(input: &str) -> String {
    let path = Path::new(input.trim());
    if input.trim().is_empty() {
        return "annotated.pdf".to_string();
    }

    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("annotated");
    let file_name = format!("{stem}_annotated.pdf");
    let mut output = path.parent().map_or_else(PathBuf::new, Path::to_path_buf);
    output.push(file_name);
    output.display().to_string()
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: *mut std::ffi::c_void,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> isize;
}

fn shell_print(path: &str) -> Result<(), String> {
    let wide_path: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let wide_op: Vec<u16> = "print\0".encode_utf16().collect();
    let ret = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            wide_op.as_ptr(),
            wide_path.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1, // SW_SHOWNORMAL
        )
    };
    if ret as i32 > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecuteW returned {}", ret))
    }
}
