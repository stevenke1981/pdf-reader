//! pdf_gui — basic PDF page display (US-003).
//!
//! Loads PDF via pdf_core, renders first page (placeholder for now), displays with basic zoom.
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
}

impl eframe::App for PdfApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("PDF Path:");
                ui.text_edit_singleline(&mut self.last_path);
                if ui.button("Load").clicked() {
                    self.load_pdf();
                    if self.pdf.is_some() {
                        self.render_current_page(ctx);
                        // Basic title update
                        // Note: for full, use _frame.set_window_title
                    }
                }
                if ui.button("Reload Page").clicked() {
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
            });

            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::RED, err);
            }

            if let Some(texture) = &self.texture {
                // Basic display with zoom (pan via drag not fully wired for simplicity in this story)
                let size = texture.size_vec2() * self.zoom;
                ui.image((texture.id(), size));
                ui.small(
                    "Drag not implemented yet; use zoom buttons. Placeholder render from pdf_core.",
                );
            } else {
                ui.label("No PDF loaded. Enter path (e.g. a real PDF file) above and click Load.");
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
