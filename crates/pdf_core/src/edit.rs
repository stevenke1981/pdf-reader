use std::collections::HashMap;

/// Unique identifier for edit objects (annotations, images).
pub type EditObjectId = u64;

/// PDF rectangle in PDF coordinate system (bottom-left origin, Y up).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PdfRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Simple RGB color for annotations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PdfColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Supported image formats for placements (placeholder).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Jpeg,
}

/// Text annotation (M2 placeholder).
#[derive(Debug, Clone)]
pub struct TextAnnotation {
    pub id: EditObjectId,
    pub text: String,
    pub rect: PdfRect,
    pub font_size_pt: f32,
    pub color: PdfColor,
}

/// Image placement (M2 placeholder; image_bytes held in memory).
#[derive(Debug, Clone)]
pub struct ImagePlacement {
    pub id: EditObjectId,
    pub image_bytes: Vec<u8>,
    pub image_format: ImageFormat,
    pub rect: PdfRect,
}

/// One editable object on a page.
#[derive(Debug, Clone)]
pub enum EditObject {
    Text(TextAnnotation),
    Image(ImagePlacement),
}

/// Edits for a single page.
#[derive(Debug, Clone, Default)]
pub struct PageEdit {
    pub page_index: usize,
    pub objects: Vec<EditObject>,
    next_id: EditObjectId,
}

impl PageEdit {
    pub fn new(page_index: usize) -> Self {
        Self {
            page_index,
            objects: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add_text(
        &mut self,
        text: String,
        rect: PdfRect,
        font_size_pt: f32,
        color: PdfColor,
    ) -> EditObjectId {
        let id = self.next_id;
        self.next_id += 1;
        let ann = TextAnnotation {
            id,
            text,
            rect,
            font_size_pt,
            color,
        };
        self.objects.push(EditObject::Text(ann));
        id
    }

    pub fn add_image(
        &mut self,
        image_bytes: Vec<u8>,
        image_format: ImageFormat,
        rect: PdfRect,
    ) -> EditObjectId {
        let id = self.next_id;
        self.next_id += 1;
        let img = ImagePlacement {
            id,
            image_bytes,
            image_format,
            rect,
        };
        self.objects.push(EditObject::Image(img));
        id
    }

    pub fn update_text(&mut self, id: EditObjectId, new_text: String) -> bool {
        for obj in &mut self.objects {
            if let EditObject::Text(ann) = obj {
                if ann.id == id {
                    ann.text = new_text;
                    return true;
                }
            }
        }
        false
    }
}

/// Top-level edit layer for a document (in-memory, non-destructive).
#[derive(Debug, Clone, Default)]
pub struct EditLayer {
    pub page_edits: HashMap<usize, PageEdit>,
    /// Basic undo/redo history (US-017). Stores snapshots before mutations.
    history: Vec<HashMap<usize, PageEdit>>,
    history_index: usize,
}

impl EditLayer {
    pub fn new() -> Self {
        Self {
            page_edits: HashMap::new(),
            history: Vec::new(),
            history_index: 0,
        }
    }

    /// Record current state for undo (call before a mutating operation).
    fn push_history(&mut self) {
        // Truncate any redo branch
        self.history.truncate(self.history_index);
        self.history.push(self.page_edits.clone());
        self.history_index = self.history.len();
    }

    /// Undo the last change. Returns true if something was undone.
    pub fn undo(&mut self) -> bool {
        if self.history_index == 0 {
            return false;
        }
        self.history_index -= 1;
        if let Some(state) = self.history.get(self.history_index) {
            self.page_edits = state.clone();
            true
        } else {
            false
        }
    }

    /// Redo the previously undone change. Returns true if something was redone.
    pub fn redo(&mut self) -> bool {
        if self.history_index >= self.history.len() {
            return false;
        }
        if let Some(state) = self.history.get(self.history_index) {
            self.page_edits = state.clone();
            self.history_index += 1;
            true
        } else {
            false
        }
    }

    pub fn for_page(&mut self, page_index: usize) -> &mut PageEdit {
        self.page_edits
            .entry(page_index)
            .or_insert_with(|| PageEdit::new(page_index))
    }

    pub fn get_page(&self, page_index: usize) -> Option<&PageEdit> {
        self.page_edits.get(&page_index)
    }

    pub fn remove_object(&mut self, page_index: usize, id: EditObjectId) -> bool {
        self.push_history();
        if let Some(page) = self.page_edits.get_mut(&page_index) {
            let before = page.objects.len();
            page.objects.retain(|obj| match obj {
                EditObject::Text(t) => t.id != id,
                EditObject::Image(i) => i.id != id,
            });
            before != page.objects.len()
        } else {
            false
        }
    }

    pub fn update_text(&mut self, page_index: usize, id: EditObjectId, new_text: String) -> bool {
        self.push_history();
        if let Some(page) = self.page_edits.get_mut(&page_index) {
            page.update_text(id, new_text)
        } else {
            false
        }
    }

    /// Move an annotation to a new position (US-009). Delta is in PDF coordinate space.
    pub fn move_object(&mut self, page_index: usize, id: EditObjectId, dx: f32, dy: f32) -> bool {
        self.push_history();
        if let Some(page) = self.page_edits.get_mut(&page_index) {
            for obj in &mut page.objects {
                match obj {
                    EditObject::Text(t) if t.id == id => {
                        t.rect.x += dx;
                        t.rect.y += dy;
                        return true;
                    }
                    EditObject::Image(i) if i.id == id => {
                        i.rect.x += dx;
                        i.rect.y += dy;
                        return true;
                    }
                    _ => {}
                }
            }
        }
        false
    }
}

/// Coordinate conversion helpers (PDF bottom-left Y-up  <->  screen top-left Y-down).
/// All functions are pure and take explicit page dimensions + zoom for clarity.
pub mod coords {
    /// Convert PDF Y (bottom-up) to screen Y (top-down) for a given page height and zoom.
    pub fn pdf_y_to_screen(pdf_y: f32, page_height_pt: f32, zoom: f32) -> f32 {
        (page_height_pt - pdf_y) * zoom
    }

    /// Convert screen Y to PDF Y.
    pub fn screen_y_to_pdf(screen_y: f32, page_height_pt: f32, zoom: f32) -> f32 {
        page_height_pt - (screen_y / zoom)
    }

    /// Convert a PDF point to screen point (accounting for Y flip and zoom).
    pub fn pdf_point_to_screen(
        pdf_x: f32,
        pdf_y: f32,
        page_height_pt: f32,
        zoom: f32,
    ) -> (f32, f32) {
        (pdf_x * zoom, pdf_y_to_screen(pdf_y, page_height_pt, zoom))
    }

    /// Convert a screen point back to PDF point.
    pub fn screen_point_to_pdf(
        screen_x: f32,
        screen_y: f32,
        page_height_pt: f32,
        zoom: f32,
    ) -> (f32, f32) {
        (
            screen_x / zoom,
            screen_y_to_pdf(screen_y, page_height_pt, zoom),
        )
    }

    /// Convert PDF rect to screen rect (Y flipped).
    pub fn pdf_rect_to_screen(
        rect: super::PdfRect,
        page_height_pt: f32,
        zoom: f32,
    ) -> super::PdfRect {
        let screen_y = pdf_y_to_screen(rect.y + rect.height, page_height_pt, zoom);
        super::PdfRect {
            x: rect.x * zoom,
            y: screen_y,
            width: rect.width * zoom,
            height: rect.height * zoom,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_layer_basic_add_remove() {
        let mut layer = EditLayer::new();
        let rect = PdfRect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 30.0,
        };
        let color = PdfColor { r: 0, g: 0, b: 0 };
        let id = layer
            .for_page(0)
            .add_text("Hello".into(), rect, 12.0, color);
        assert_eq!(layer.get_page(0).unwrap().objects.len(), 1);
        assert!(layer.remove_object(0, id));
        assert_eq!(layer.get_page(0).unwrap().objects.len(), 0);
    }

    #[test]
    fn coords_y_flip_roundtrip() {
        let page_h = 792.0;
        let zoom = 2.0;
        let pdf_y = 100.0;
        let screen_y = coords::pdf_y_to_screen(pdf_y, page_h, zoom);
        let back = coords::screen_y_to_pdf(screen_y, page_h, zoom);
        assert!((back - pdf_y).abs() < 0.001);
    }

    #[test]
    fn edit_layer_per_page_isolation() {
        let mut layer = EditLayer::new();
        let rect = PdfRect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 30.0,
        };
        let color = PdfColor { r: 0, g: 0, b: 0 };

        let id0 = layer
            .for_page(0)
            .add_text("Page0 text".into(), rect, 12.0, color);
        let id1 = layer
            .for_page(1)
            .add_text("Page1 text".into(), rect, 12.0, color);

        assert_eq!(layer.get_page(0).unwrap().objects.len(), 1);
        assert_eq!(layer.get_page(1).unwrap().objects.len(), 1);

        // Removing from page 0 should not affect page 1
        assert!(layer.remove_object(0, id0));
        assert_eq!(layer.get_page(0).unwrap().objects.len(), 0);
        assert_eq!(layer.get_page(1).unwrap().objects.len(), 1);

        // Page 1 annotation should still be removable independently
        assert!(layer.remove_object(1, id1));
        assert_eq!(layer.get_page(1).unwrap().objects.len(), 0);
    }

    #[test]
    fn coords_point_roundtrip_multiple_zooms() {
        let page_h = 842.0; // A4 height in points

        for zoom in [0.5, 1.0, 1.5, 2.0, 3.0] {
            let pdf_x = 100.0;
            let pdf_y = 200.0;

            let (screen_x, screen_y) = coords::pdf_point_to_screen(pdf_x, pdf_y, page_h, zoom);
            let (back_x, back_y) = coords::screen_point_to_pdf(screen_x, screen_y, page_h, zoom);

            assert!((back_x - pdf_x).abs() < 0.001, "zoom {} x failed", zoom);
            assert!((back_y - pdf_y).abs() < 0.001, "zoom {} y failed", zoom);
        }
    }

    #[test]
    fn coords_rect_roundtrip() {
        let page_h = 792.0;
        let zoom = 1.5;

        let pdf_rect = super::PdfRect {
            x: 50.0,
            y: 100.0,
            width: 200.0,
            height: 80.0,
        };

        let screen_rect = coords::pdf_rect_to_screen(pdf_rect, page_h, zoom);

        // Basic sanity: after conversion, dimensions should be scaled
        assert!((screen_rect.width - pdf_rect.width * zoom).abs() < 0.001);
        assert!((screen_rect.height - pdf_rect.height * zoom).abs() < 0.001);

        // Y should be flipped
        let expected_screen_y = (page_h - (pdf_rect.y + pdf_rect.height)) * zoom;
        assert!((screen_rect.y - expected_screen_y).abs() < 0.001);
    }
}
