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

use lopdf::{Dictionary, Document, Object, ObjectId};
use pdfium_render::prelude::*;
use std::cell::RefCell;
use std::path::Path;

use crate::edit::EditObject;

/// Error type for pdf_core document operations (M1).
/// TODO: Move to dedicated error.rs in later milestone.
#[derive(Debug)]
pub enum PdfError {
    LoadFailed(String),
    PageNotFound(usize),
    RenderFailed(String),
    PasswordRequired,
    IncorrectPassword,
}

impl std::fmt::Display for PdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PdfError::LoadFailed(msg) => write!(f, "Failed to load PDF: {}", msg),
            PdfError::PageNotFound(idx) => write!(f, "Page {} not found", idx),
            PdfError::RenderFailed(msg) => write!(f, "Render failed: {}", msg),
            PdfError::PasswordRequired => write!(
                f,
                "This PDF is password-protected. Please enter the password."
            ),
            PdfError::IncorrectPassword => write!(f, "Incorrect password. Please try again."),
        }
    }
}

impl std::error::Error for PdfError {}

/// Minimal loaded PDF document (M1 skeleton).
/// TODO (M1 continuation): replace String error with proper thiserror enum once error.rs exists.
/// TODO: use `inner` for page metadata / content stream access once PageInfo is implemented.
#[derive(Debug)]
#[allow(dead_code)]
pub struct PdfDocument {
    inner: Document,
    page_count: usize,
    path: std::path::PathBuf,
    /// In-memory edit layer (M2 foundation). Non-destructive.
    pub edit_layer: crate::edit::EditLayer,
    /// Very simple render cache for US-007 (current page + exact scale).
    last_render: RefCell<Option<(usize, f32, RenderedPage)>>,
    /// Password for encrypted PDFs (stored for re-rendering with pdfium)
    password: Option<String>,
}

impl PdfDocument {
    /// Load a PDF from filesystem path.
    /// Supports paths with Chinese characters / spaces (Windows priority).
    /// Returns PasswordRequired if the PDF is encrypted.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, PdfError> {
        Self::open_with_password(path, None)
    }

    /// Load a PDF with an optional password.
    /// If the PDF is encrypted and no password is provided, returns PasswordRequired.
    /// If the password is incorrect, returns IncorrectPassword.
    pub fn open_with_password<P: AsRef<Path>>(
        path: P,
        password: Option<&str>,
    ) -> Result<Self, PdfError> {
        let path_buf = path.as_ref().to_path_buf();
        let mut doc = Document::load(&path_buf).map_err(|e| PdfError::LoadFailed(e.to_string()))?;

        // Check if encrypted and decrypt if needed
        if doc.is_encrypted() {
            let pwd = password.unwrap_or("");
            doc.decrypt(pwd).map_err(|e| {
                let err_str = e.to_string();
                if err_str.contains("incorrect") || err_str.contains("Incorrect") {
                    PdfError::IncorrectPassword
                } else if password.is_none() || pwd.is_empty() {
                    PdfError::PasswordRequired
                } else {
                    PdfError::IncorrectPassword
                }
            })?;
        }

        let page_count = doc.get_pages().len();
        Ok(Self {
            inner: doc,
            page_count,
            path: path_buf,
            edit_layer: crate::edit::EditLayer::new(),
            last_render: RefCell::new(None),
            password: password.map(|s| s.to_string()),
        })
    }

    pub fn page_count(&self) -> usize {
        self.page_count
    }

    /// Get basic page metadata for the given 0-based index.
    /// Returns None if index >= page_count or if parsing fails.
    /// MediaBox is used for width/height (in points). Rotation from /Rotate field (default 0).
    pub fn get_page_info(&self, index: usize) -> Option<PageInfo> {
        if index >= self.page_count {
            return None;
        }

        let pages = self.inner.get_pages();
        // In lopdf 0.31: values() are the ObjectId of the pages
        let page_object_ids: Vec<_> = pages.values().cloned().collect();
        if let Some(page_id) = page_object_ids.get(index) {
            if let Ok(page_obj) = self.inner.get_object(*page_id) {
                if let Ok(dict) = page_obj.as_dict() {
                    // MediaBox: [left, bottom, right, top]
                    if let Ok(mediabox) = dict.get(b"MediaBox") {
                        if let Ok(arr) = mediabox.as_array() {
                            if arr.len() >= 4 {
                                let width = (arr[2].as_float().unwrap_or(0.0)
                                    - arr[0].as_float().unwrap_or(0.0))
                                .abs();
                                let height = (arr[3].as_float().unwrap_or(0.0)
                                    - arr[1].as_float().unwrap_or(0.0))
                                .abs();

                                let rotation =
                                    dict.get(b"Rotate").and_then(|r| r.as_i64()).unwrap_or(0)
                                        as i32;

                                return Some(PageInfo {
                                    page_index: index,
                                    width_pt: width,
                                    height_pt: height,
                                    rotation_deg: rotation,
                                });
                            }
                        }
                    }
                }
            }
        }

        // Fallback if MediaBox missing (rare for valid PDFs)
        None
    }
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

/// Basic rendered page result (M1 target).
#[derive(Debug, Clone)]
pub struct RenderedPage {
    pub width_px: u32,
    pub height_px: u32,
    pub rgba: Vec<u8>, // Premultiplied RGBA
}

impl PdfDocument {
    /// Render a page to RGBA bitmap at given scale using real Pdfium.
    pub fn render_page(&self, index: usize, scale: f32) -> Result<RenderedPage, PdfError> {
        // Simple cache for US-007: hit if same page and exact same scale
        if let Some((cached_page, cached_scale, cached)) = &*self.last_render.borrow() {
            if *cached_page == index && (*cached_scale - scale).abs() < 0.001 {
                return Ok(cached.clone());
            }
        }

        let info = self
            .get_page_info(index)
            .ok_or(PdfError::PageNotFound(index))?;

        let width_px = (info.width_pt * scale).max(1.0) as u32;
        let height_px = (info.height_pt * scale).max(1.0) as u32;

        // Try to bind and render with Pdfium (requires pdfium.dll on Windows)
        // US-016: Very clear, actionable error for missing runtime
        let bind_result =
            Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./"))
                .or_else(|_| Pdfium::bind_to_system_library());

        let pdfium = match bind_result {
            Ok(library) => Pdfium::new(library),
            Err(e) => {
                return Err(PdfError::RenderFailed(
                    format!(
                        "pdfium.dll not found.\n\n\
                         On Windows: Download pdfium.dll (x64) from https://github.com/bblanchon/pdfium-binaries/releases\n\
                         and place it next to the .exe or in a folder listed in PATH.\n\n\
                         Technical detail: {}",
                        e
                    )
                ));
            }
        };

        let document = pdfium
            .load_pdf_from_file(&self.path, self.password.as_deref())
            .map_err(|e| {
                PdfError::RenderFailed(format!("Failed to open PDF with Pdfium: {}", e))
            })?;

        let page = document
            .pages()
            .get(index as u16)
            .map_err(|e| PdfError::RenderFailed(format!("Failed to get page {}: {}", index, e)))?;

        let bitmap = page
            .render(width_px as i32, height_px as i32, None)
            .map_err(|e| PdfError::RenderFailed(format!("Pdfium render failed: {}", e)))?;

        let rgba = bitmap.as_raw_bytes().to_vec();

        let result = RenderedPage {
            width_px,
            height_px,
            rgba,
        };

        // Store in cache
        *self.last_render.borrow_mut() = Some((index, scale, result.clone()));

        Ok(result)
    }

    /// Save the PDF with all current edit_layer annotations merged in as standard PDF annotations.
    /// Text annotations are written as /FreeText (visible in Adobe, Chrome, Edge, etc.).
    /// This is non-destructive to the original file (caller chooses output path).
    pub fn save_with_annotations<P: AsRef<Path>>(&self, output_path: P) -> Result<(), PdfError> {
        let mut doc = self.inner.clone();

        // Get page object ids in order (0-based index)
        let page_object_ids: Vec<ObjectId> = doc.get_pages().values().cloned().collect();

        for (page_index, &page_id) in page_object_ids.iter().enumerate() {
            if let Some(page_edit) = self.edit_layer.get_page(page_index) {
                if page_edit.objects.is_empty() {
                    continue;
                }

                // First, collect the annotation dictionaries we need to create for this page
                // (we do this without holding a mutable borrow on the document's page)
                let mut new_annots: Vec<Object> = Vec::new();

                for obj in &page_edit.objects {
                    if let EditObject::Text(ta) = obj {
                        let mut annot_dict = Dictionary::new();
                        annot_dict.set("Type", Object::Name(b"Annot".to_vec()));
                        annot_dict.set("Subtype", Object::Name(b"FreeText".to_vec()));

                        let rect = vec![
                            Object::Real(ta.rect.x),
                            Object::Real(ta.rect.y),
                            Object::Real(ta.rect.x + ta.rect.width),
                            Object::Real(ta.rect.y + ta.rect.height),
                        ];
                        annot_dict.set("Rect", Object::Array(rect));

                        annot_dict.set(
                            "Contents",
                            Object::string_literal(ta.text.clone().into_bytes()),
                        );

                        annot_dict.set("DA", Object::string_literal(b"/Helv 12 Tf 0 g".to_vec()));

                        new_annots.push(Object::Dictionary(annot_dict));
                    }
                }

                if new_annots.is_empty() {
                    continue;
                }

                // Now add the annotation objects and collect their IDs
                let mut annot_ids: Vec<ObjectId> = Vec::new();
                for annot_obj in new_annots {
                    let id = doc.add_object(annot_obj);
                    annot_ids.push(id);
                }

                // Now safely mutate the page to attach the references
                let page_obj = doc.get_object_mut(page_id).map_err(|e| {
                    PdfError::LoadFailed(format!("Failed to get page {}: {}", page_index, e))
                })?;

                let page_dict = page_obj.as_dict_mut().map_err(|_| {
                    PdfError::LoadFailed(format!("Page {} is not a dictionary", page_index))
                })?;

                // Get or create /Annots array
                let annots_array = if let Ok(existing) = page_dict.get_mut(b"Annots") {
                    if let Ok(arr) = existing.as_array_mut() {
                        arr
                    } else {
                        *existing = Object::Array(vec![]);
                        existing.as_array_mut().expect("we just set it to Array")
                    }
                } else {
                    page_dict.set(b"Annots", Object::Array(vec![]));
                    page_dict
                        .get_mut(b"Annots")
                        .unwrap()
                        .as_array_mut()
                        .expect("just created")
                };

                for id in annot_ids {
                    annots_array.push(Object::Reference(id));
                }
            }
        }

        // Save the modified document
        doc.save(output_path).map_err(|e| {
            PdfError::LoadFailed(format!("Failed to save PDF with annotations: {}", e))
        })?;

        Ok(())
    }

    /// US-017: Basic undo for the last annotation action.
    pub fn undo(&mut self) -> bool {
        self.edit_layer.undo()
    }

    /// US-017: Redo the last undone annotation action.
    pub fn redo(&mut self) -> bool {
        self.edit_layer.redo()
    }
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
