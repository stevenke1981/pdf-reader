//! pdf_gui — basic PDF page display + navigation (US-003 / US-004).
//!
//! Loads PDF via pdf_core, renders pages with placeholder, basic zoom/pan-ready display + keyboard/mouse navigation.
//! All PDF logic in pdf_core.

use eframe::egui;
use pdf_core::PdfDocument;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 700.0])
            .with_title("PDF Reader"),
        ..Default::default()
    };

    eframe::run_native(
        "PDF Reader",
        options,
        Box::new(|_cc| Box::new(PdfApp::default())),
    )
}

#[derive(Default)]
struct PdfApp {
    pdf: Option<PdfDocument>,
    current_page: usize,
    zoom: f32,
    offset: egui::Vec2,
    texture: Option<egui::TextureHandle>,
    last_path: String,
    error: Option<String>,
    // US-008: simple text annotation mode
    adding_text: bool,
    pending_text: String,
    pending_pos: Option<egui::Pos2>,
    // US-010: editing existing annotation
    editing_id: Option<u64>,
    editing_text: String,
    // US-014: Save As dialog state
    show_save_as: bool,
    save_as_path: String,
    save_success: Option<String>,
}

impl eframe::App for PdfApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // US-014: Top menu bar with non-destructive "另存新檔"
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("另存新檔... (Save As)").clicked() {
                        self.show_save_as = true;
                        if self.pdf.is_some() {
                            // Suggest a default name next to the original
                            let original = &self.last_path;
                            self.save_as_path = if original.is_empty() {
                                "output_annotated.pdf".to_string()
                            } else {
                                // Simple default: append _annotated before extension
                                if let Some(dot) = original.rfind('.') {
                                    format!("{}_annotated{}", &original[..dot], &original[dot..])
                                } else {
                                    format!("{}_annotated.pdf", original)
                                }
                            };
                        }
                        ui.close_menu();
                    }
                });
            });
        });

        // Keyboard + mouse wheel navigation (US-004)
        // Use egui 0.27+ input reader closure to avoid E0061/E0282
        let mut page_delta: isize = 0;
        let mut zoom_delta: f32 = 0.0;
        let mut do_fit = false;

        ctx.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::PageUp) {
                page_delta = -1;
            }
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::PageDown) {
                page_delta = 1;
            }
            if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                zoom_delta = 1.25;
            }
            if i.key_pressed(egui::Key::Minus) {
                zoom_delta = 0.8;
            }
            if i.key_pressed(egui::Key::F) {
                do_fit = true;
            }
            if i.raw_scroll_delta.y != 0.0 {
                zoom_delta = if i.raw_scroll_delta.y > 0.0 { 1.1 } else { 0.9 };
            }
        });

        // Apply navigation/zoom outside the input closure (safe mutation)
        if page_delta < 0 && self.current_page > 0 {
            self.current_page -= 1;
            self.render_current_page(ctx);
        } else if page_delta > 0 {
            if let Some(pdf) = &self.pdf {
                if self.current_page + 1 < pdf.page_count() {
                    self.current_page += 1;
                    self.render_current_page(ctx);
                }
            }
        }

        if zoom_delta > 0.0 {
            if do_fit {
                self.zoom = 1.0;
                self.offset = egui::Vec2::ZERO;
            } else {
                self.zoom = (self.zoom * zoom_delta).clamp(0.1, 10.0);
            }
            self.render_current_page(ctx);
        } else if do_fit {
            self.zoom = 1.0;
            self.offset = egui::Vec2::ZERO;
            self.render_current_page(ctx);
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // Top bar with filename and page info (for title-like display)
            ui.horizontal(|ui| {
                ui.label("PDF Path:");
                ui.text_edit_singleline(&mut self.last_path);
                if ui.button("Browse...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("PDF", &["pdf"])
                        .pick_file()
                    {
                        self.last_path = path.display().to_string();
                    }
                }
                if ui.button("Load").clicked() {
                    self.load_pdf();
                    if self.pdf.is_some() {
                        self.render_current_page(ctx);
                    }
                }
                if ui.button("Reload").clicked() {
                    self.render_current_page(ctx);
                }
            });

            ui.horizontal(|ui| {
                if ui.button("Prev").clicked() && self.current_page > 0 {
                    self.current_page -= 1;
                    self.render_current_page(ctx);
                }
                ui.label(format!("Page {}", self.current_page + 1));
                if ui.button("Next").clicked() {
                    if let Some(pdf) = &self.pdf {
                        if self.current_page + 1 < pdf.page_count() {
                            self.current_page += 1;
                            self.render_current_page(ctx);
                        }
                    }
                }
                ui.separator();
                if ui.button("Zoom -").clicked() {
                    self.zoom = (self.zoom * 0.8).max(0.1);
                    self.render_current_page(ctx);
                }
                ui.label(format!("Zoom: {:.0}%", self.zoom * 100.0));
                if ui.button("Zoom +").clicked() {
                    self.zoom = (self.zoom * 1.25).min(10.0);
                    self.render_current_page(ctx);
                }
                if ui.button("Fit").clicked() {
                    self.zoom = 1.0;
                    self.offset = egui::Vec2::ZERO;
                    self.render_current_page(ctx);
                }

                ui.separator();
                if ui.button("Add Text").clicked() {
                    self.adding_text = true;
                    self.pending_text.clear();
                }
            });

            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::RED, err);
            }

            if let Some(texture) = &self.texture {
                let size = texture.size_vec2() * self.zoom;
                let image_response = ui.image((texture.id(), size));

                // US-008: Click to place text annotation
                if self.adding_text && image_response.clicked() {
                    if let Some(pointer_pos) = ctx.pointer_latest_pos() {
                        self.pending_pos = Some(pointer_pos);
                    }
                }

                ui.small("Keyboard: ←/→ pages, +/- zoom, F fit, mouse wheel zoom. Use 'Add Text' to annotate.");

                // Simple input UI when adding text
                if self.adding_text {
                    egui::Window::new("Add Text Annotation")
                        .collapsible(false)
                        .show(ctx, |ui| {
                            ui.text_edit_singleline(&mut self.pending_text);
                            ui.horizontal(|ui| {
                                if ui.button("Add").clicked() && !self.pending_text.trim().is_empty() {
                                    if let Some(pdf) = &mut self.pdf {
                                        // Use captured click position if available, else default
                                        let (x, y) = if let Some(pos) = self.pending_pos {
                                            (pos.x / self.zoom, pos.y / self.zoom)
                                        } else {
                                            (50.0, 50.0)
                                        };
                                        let rect = pdf_core::PdfRect {
                                            x,
                                            y,
                                            width: 180.0,
                                            height: 28.0,
                                        };
                                        let color = pdf_core::PdfColor { r: 0, g: 0, b: 0 };
                                        pdf.edit_layer.for_page(self.current_page)
                                            .add_text(self.pending_text.clone(), rect, 14.0, color);
                                    }
                                    self.adding_text = false;
                                    self.pending_text.clear();
                                    self.pending_pos = None;
                                }
                                if ui.button("Cancel").clicked() {
                                    self.adding_text = false;
                                    self.pending_text.clear();
                                    self.pending_pos = None;
                                }
                            });
                        });
                }

                // List + edit existing text annotations (US-010)
                if let Some(pdf) = &self.pdf {
                    if let Some(page_edit) = pdf.edit_layer.get_page(self.current_page) {
                        ui.collapsing("Annotations on this page", |ui| {
                            for obj in &page_edit.objects {
                                if let pdf_core::EditObject::Text(ann) = obj {
                                    ui.horizontal(|ui| {
                                        ui.label(format!("• {}", ann.text));
                                        if ui.button("Edit").clicked() {
                                            self.editing_id = Some(ann.id);
                                            self.editing_text = ann.text.clone();
                                        }
                                    });
                                }
                            }
                        });
                    }
                }

                // Editing window (US-010)
                if let Some(id) = self.editing_id {
                    egui::Window::new("Edit Annotation")
                        .collapsible(false)
                        .show(ctx, |ui| {
                            ui.text_edit_singleline(&mut self.editing_text);
                            ui.horizontal(|ui| {
                                if ui.button("Save").clicked() {
                                    if let Some(pdf) = &mut self.pdf {
                                        pdf.edit_layer.update_text(self.current_page, id, self.editing_text.clone());
                                    }
                                    self.editing_id = None;
                                    self.editing_text.clear();
                                }
                                if ui.button("Cancel").clicked() {
                                    self.editing_id = None;
                                    self.editing_text.clear();
                                }
                            });
                        });
                }

                // US-014: Save As dialog (non-destructive by design)
                if self.show_save_as {
                    egui::Window::new("另存新檔 (Save As)")
                        .collapsible(false)
                        .show(ctx, |ui| {
                            ui.label("Output path (will not overwrite original):");
                            ui.horizontal(|ui| {
                                ui.text_edit_singleline(&mut self.save_as_path);
                                if ui.button("Browse...").clicked() {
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
                                if ui.button("Save").clicked() {
                                    if let Some(pdf) = &self.pdf {
                                        match pdf.save_with_annotations(&self.save_as_path) {
                                            Ok(()) => {
                                                self.save_success = Some(format!("Saved to {}", self.save_as_path));
                                                self.error = None;
                                            }
                                            Err(e) => {
                                                self.error = Some(format!("Save failed: {}", e));
                                            }
                                        }
                                    }
                                    self.show_save_as = false;
                                }
                                if ui.button("Cancel").clicked() {
                                    self.show_save_as = false;
                                }
                            });

                            if let Some(msg) = &self.save_success {
                                ui.colored_label(egui::Color32::GREEN, msg);
                            }
                        });
                }
            } else {
                ui.label("No PDF loaded. Enter path above and click Load.");
            }
        });
    }
}

impl PdfApp {
    fn load_pdf(&mut self) {
        self.error = None;
        self.texture = None;
        match PdfDocument::open(&self.last_path) {
            Ok(pdf) => {
                self.pdf = Some(pdf);
                self.current_page = 0;
                self.zoom = 1.0;
                self.offset = egui::Vec2::ZERO;
                // Note: real texture upload would happen here with egui ctx
                self.error = Some(
                    "PDF loaded (render is placeholder until full pdfium). Use Reload Page."
                        .to_string(),
                );
            }
            Err(e) => {
                self.error = Some(format!("Load failed: {}", e));
            }
        }
    }

    fn render_current_page(&mut self, ctx: &egui::Context) {
        if let Some(pdf) = &self.pdf {
            match pdf.render_page(self.current_page, self.zoom) {
                Ok(rendered) => {
                    // Upload RGBA as egui texture
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(
                        [rendered.width_px as usize, rendered.height_px as usize],
                        &rendered.rgba,
                    );
                    self.texture = Some(ctx.load_texture(
                        "pdf_page",
                        color_image,
                        egui::TextureOptions::default(),
                    ));
                    self.error = None;
                }
                Err(e) => {
                    self.error = Some(format!("Render error: {}", e));
                }
            }
        }
    }
}
