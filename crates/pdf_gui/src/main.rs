//! pdf_gui — egui/eframe desktop app, canvas, clipboard, font loading, commands.
//!
//! See plan.md M0-M6 and AGENTS.md for rules.
//! Only UI state and interaction; delegate all PDF ops to pdf_core.

use pdf_core::document; // will expand in M1+

fn main() {
    // TODO (M1): replace with real eframe::run_native + PdfEditorApp
    // Minimal stub so cargo check --workspace passes in M0.
    println!("pdf_gui placeholder — see plan.md for M1 GUI bootstrap");
}
