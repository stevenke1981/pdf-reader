//! PDF document loading and basic page metadata (M1 target).
//!
//! This module will eventually hold:
//! - PdfDocumentManager (core state)
//! - PageInfo (dimensions, rotation, boxes)
//! - Integration with pdfium-render for bitmaps (M1)
//! - EditLayer for annotations/images (M2+)
//!
//! Current step: minimal lopdf-based loader returning page count.
//! All persistent objects must use PDF coordinate system (origin bottom-left, Y up).

use lopdf::Document;
use std::path::Path;

/// Minimal loaded PDF document (M1 skeleton).
/// TODO (M1 continuation): replace String error with proper thiserror enum once error.rs exists.
/// TODO: use `inner` for page metadata / content stream access once PageInfo is implemented.
#[derive(Debug)]
pub struct PdfDocument {
    #[allow(dead_code)]
    inner: Document,
    page_count: usize,
}

impl PdfDocument {
    /// Load a PDF from filesystem path.
    /// Supports paths with Chinese characters / spaces (Windows priority).
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let doc = Document::load(path).map_err(|e| format!("lopdf load failed: {e}"))?;
        let page_count = doc.get_pages().len();
        Ok(Self {
            inner: doc,
            page_count,
        })
    }

    pub fn page_count(&self) -> usize {
        self.page_count
    }

    // TODO (M1 continuation): expose PageInfo for each page (MediaBox, rotation, etc.)
    // TODO (M2+): attach EditLayer
}

/// Placeholder for future per-page metadata.
#[derive(Debug, Clone)]
pub struct PageInfo {
    pub page_index: usize,
    pub width_pt: f32,
    pub height_pt: f32,
    pub rotation_deg: i32,
    // TODO: CropBox, BleedBox, etc. when needed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_nonexistent_pdf_returns_error() {
        let result = PdfDocument::open("nonexistent_file_12345.pdf");
        assert!(result.is_err());
    }
}
