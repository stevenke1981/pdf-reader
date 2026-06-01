use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    #[allow(dead_code)]
    En,
    ZhTw,
}

pub struct Translations {
    #[allow(dead_code)]
    locale: Locale,
    map: HashMap<&'static str, &'static str>,
}

impl Translations {
    pub fn new(locale: Locale) -> Self {
        let map = match locale {
            Locale::En => HashMap::new(),
            Locale::ZhTw => zh_tw_map(),
        };
        Self { locale, map }
    }

    pub fn tr(&self, key: &'static str) -> &str {
        self.map.get(key).copied().unwrap_or(key)
    }
}

fn zh_tw_map() -> HashMap<&'static str, &'static str> {
    let mut m = HashMap::new();
    // Window / App
    m.insert("PDF Reader", "PDF 閱讀器");
    m.insert("Open a PDF to begin.", "開啟 PDF 檔案以開始。");
    m.insert("Windows PDF viewer/editor", "Windows PDF 檢視器／編輯器");

    // Top bar
    m.insert("Print", "列印");
    m.insert("Save As", "另存新檔");
    m.insert("Open", "開啟");

    // Tools panel
    m.insert("Tools", "工具");
    m.insert("PDF path", "PDF 路徑");
    m.insert("Browse", "瀏覽");
    m.insert("Load", "載入");
    m.insert("Reload", "重新載入");
    m.insert("Pages:", "頁數：");
    m.insert("Page size:", "頁面大小：");
    m.insert("pt", "pt");
    m.insert("Preview", "預覽");

    // Page controls
    m.insert("Page", "頁面");
    m.insert("Prev", "上一頁");
    m.insert("Next", "下一頁");

    // Zoom controls
    m.insert("Zoom", "縮放");
    m.insert("100%", "100%");

    // Edit controls
    m.insert("Edit", "編輯");
    m.insert("Text annotation", "文字註解");
    m.insert("Undo", "復原");
    m.insert("Redo", "重做");
    m.insert("Save As...", "另存新檔...");
    m.insert("Click the page, then enter text.", "點擊頁面後輸入文字。");
    m.insert("Refresh page", "重新整理頁面");

    // Annotation panel
    m.insert("Annotations", "註解");
    m.insert("No PDF loaded.", "未載入 PDF。");
    m.insert("No annotations on this page.", "此頁面無註解。");
    m.insert("Edit", "編輯");
    m.insert("Delete", "刪除");

    // Empty state
    m.insert("Open a PDF", "開啟 PDF");
    m.insert(
        "Use Browse or paste a file path on the left.",
        "使用「瀏覽」或貼上檔案路徑。",
    );

    // Text annotation dialog
    m.insert("Text", "文字");
    m.insert(
        "Click the PDF page to choose a position.",
        "點擊 PDF 頁面選擇位置。",
    );
    m.insert("Add", "新增");
    m.insert("Cancel", "取消");

    // Edit annotation dialog
    m.insert("Edit annotation", "編輯註解");
    m.insert("Save", "儲存");

    // Save As dialog
    m.insert("Output PDF", "輸出 PDF");
    m.insert("Save", "儲存");

    // Status / Error messages
    m.insert("Choose a PDF file first.", "請先選擇 PDF 檔案。");
    m.insert("PDF loaded.", "PDF 已載入。");
    m.insert("Rendered page", "已渲染第");
    m.insert("Annotation added.", "已新增註解。");
    m.insert("Saved to", "已儲存至");
    m.insert("Open a PDF before saving.", "請先開啟 PDF 再儲存。");
    m.insert("Printing...", "正在列印...");
    m.insert("Print failed:", "列印失敗：");
    m.insert("Print Preview", "列印預覽");
    m.insert("Total pages", "總頁數");
    m.insert("Page range", "頁面範圍");
    m.insert("All pages", "所有頁面");
    m.insert("Current page", "目前頁面");
    m.insert("Custom:", "自訂：");
    m.insert("Load failed:", "載入失敗：");
    m.insert("Save failed:", "儲存失敗：");

    // Password dialog
    m.insert("Password Required", "需要密碼");
    m.insert("This PDF is password-protected.", "此 PDF 受密碼保護。");
    m.insert("Password", "密碼");
    m.insert(
        "Incorrect password. Please try again.",
        "密碼不正確，請重試。",
    );
    m
}
