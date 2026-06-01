//! pdf_core — PDF loading, rendering, edit model, and standard PDF export.
//!
//! See plan.md and spec.md for full responsibilities and data model.
//! All PDF structure work (lopdf, Pdfium) must live here. No GUI code.

pub mod document;

pub use document::{PageInfo, PdfDocument, PdfError, RenderedPage};
// TODO (M1+): pub mod render; pub mod edit; pub mod export; pub mod error;
