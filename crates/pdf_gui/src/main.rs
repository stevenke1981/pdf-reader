//! pdf_gui — minimal eframe app for M0 skeleton.
//!
//! Opens a blank native window titled "PDF Reader (M0)".
//! All real PDF logic stays in pdf_core (see plan.md / spec.md).
//!
//! TODO (M1+): replace with real PdfEditorApp, canvas, fonts, commands per spec.md §5.2

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("PDF Reader (M0)"),
        ..Default::default()
    };

    eframe::run_native("PDF Reader (M0)", options, Box::new(|_cc| Box::new(M0App)))
}

#[derive(Default)]
struct M0App;

impl eframe::App for M0App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("PDF Reader — M0 skeleton");
                ui.label("Blank window only. See plan.md for next milestones.");
                ui.label("Close window to exit.");
            });
        });
    }
}
