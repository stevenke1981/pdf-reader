# PDF 檢視/編輯器規格

## 1. 產品範圍

本 App 是一個 Windows 優先的 Rust 桌面 PDF 檢視與輕量編輯器。它不是完整 Acrobat 替代品，第一版聚焦於可靠檢視、文字註解、圖片貼上與標準 PDF 輸出。

## 2. 使用者需求

### 必要需求

- 開啟本機 PDF 檔案。
- 顯示含中文、日文、英文與混合語言的 PDF。
- 支援翻頁、縮放、拖曳瀏覽。
- 在指定頁面加入文字註解。
- 從 Windows 剪貼簿貼上圖片。
- 移動、調整大小與刪除新增的註解或圖片。
- 將修改另存為標準 PDF。
- 輸出 PDF 可被 Adobe Acrobat、Chrome、Edge 與其他常見 PDF App 開啟。

### 暫不納入第一版

- 直接編輯原 PDF 內既有文字。
- OCR。
- 表單填寫與數位簽章。
- PDF/A、PDF/X 等專用合規輸出。
- 多人協作與雲端同步。
- 複雜向量繪圖工具。

## 3. 非功能需求

- 主要平台：Windows 10 / Windows 11。
- 語言：Rust stable。
- 大型 PDF 應採用頁面快取，避免一次渲染全部頁面。
- 修改操作預設非破壞式，優先另存新檔。
- GUI 必須能顯示 CJK 文字。
- 儲存結果必須是 PDF 標準結構，不得只輸出截圖式 PDF。

## 4. 系統架構

系統分為兩個主要 crate：

- `pdf_core`：PDF 載入、渲染、編輯資料模型與輸出。
- `pdf_gui`：桌面視窗、畫布互動、工具列、剪貼簿與使用者操作。

```text
pdf_gui
  ├─ App state
  ├─ Canvas interaction
  ├─ Clipboard integration
  ├─ Font loading
  └─ Commands / undo redo

pdf_core
  ├─ Document loading
  ├─ Pdfium rendering
  ├─ Edit model
  ├─ Coordinate conversion helpers
  └─ Standard PDF export via lopdf
```

## 5. crate 設計

### 5.1 pdf_core

職責：

- 載入 PDF。
- 讀取頁數、頁面尺寸、旋轉角度與 page boxes。
- 使用 Pdfium 將頁面渲染為 bitmap。
- 管理新增的文字註解與圖片物件。
- 將編輯結果寫回標準 PDF。

建議模組：

```text
src/
├── lib.rs
├── document.rs
├── render.rs
├── edit.rs
├── export.rs
└── error.rs
```

核心型別：

```rust
pub struct PdfDocumentManager {
    pub page_count: usize,
    // 內部持有 lopdf::Document 與 Pdfium handle。
}

pub struct PageInfo {
    pub page_index: usize,
    pub width_pt: f32,
    pub height_pt: f32,
    pub rotation_deg: i32,
}

pub struct RenderedPage {
    pub width_px: u32,
    pub height_px: u32,
    pub rgba: Vec<u8>,
}

pub struct EditLayer {
    pub page_edits: Vec<PageEdit>,
}

pub struct PageEdit {
    pub page_index: usize,
    pub objects: Vec<EditObject>,
}

pub enum EditObject {
    Text(TextAnnotation),
    Image(ImagePlacement),
}

pub struct TextAnnotation {
    pub id: EditObjectId,
    pub text: String,
    pub rect: PdfRect,
    pub font_size_pt: f32,
    pub color: PdfColor,
}

pub struct ImagePlacement {
    pub id: EditObjectId,
    pub image_bytes: Vec<u8>,
    pub image_format: ImageFormat,
    pub rect: PdfRect,
}

pub struct PdfRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
```

### 5.2 pdf_gui

職責：

- 啟動 egui / eframe 視窗。
- 載入 CJK GUI 字型。
- 開啟檔案、另存新檔。
- 顯示 PDF 頁面 texture。
- 管理畫布上的選取、拖曳、縮放、貼上、文字輸入。
- 將使用者操作轉成 command，更新 `pdf_core` 的 edit model。

建議模組：

```text
src/
├── main.rs
├── app.rs
├── canvas.rs
├── commands.rs
└── fonts.rs
```

核心型別：

```rust
pub struct PdfEditorApp {
    pub document: Option<OpenDocument>,
    pub current_page: usize,
    pub zoom: f32,
    pub tool: Tool,
    pub selection: Option<EditObjectId>,
    pub undo_stack: Vec<Command>,
    pub redo_stack: Vec<Command>,
}

pub enum Tool {
    Pan,
    Select,
    Text,
    Image,
}
```

## 6. PDF 渲染規格

### 6.1 Pdfium

Pdfium 負責讀取與渲染 PDF 頁面。它應處理：

- PDF 內嵌字型。
- Windows 系統字型 fallback。
- CJK 字型與編碼。
- 頁面旋轉。
- transparency、image、vector content。

Windows 發佈版本必須提供 Pdfium runtime 檢查：

- 啟動時檢查 `pdfium.dll` 是否可載入。
- 載入失敗時顯示可理解的錯誤訊息。
- release package 應包含固定版本的 `pdfium.dll`，降低使用者安裝成本。

### 6.2 頁面快取

渲染結果應以頁碼與縮放倍率作為 key：

```text
RenderCacheKey = (document_id, page_index, zoom_bucket)
```

快取策略：

- 目前頁優先。
- 預載前後各一頁。
- 記憶體達到限制時淘汰最久未使用頁面。

## 7. 座標系統

PDF 座標：

- 單位：point。
- 原點：頁面左下角。
- X 軸向右。
- Y 軸向上。

egui 畫布座標：

- 單位：pixel / logical point。
- 原點：畫布左上角。
- X 軸向右。
- Y 軸向下。

所有物件儲存時必須使用 PDF 座標。GUI 僅在顯示與互動時轉換：

```text
screen_x = page_left + pdf_x * zoom
screen_y = page_top + (page_height_pt - pdf_y - object_height_pt) * zoom
```

若頁面有 rotation 或 CropBox，座標轉換必須納入 `PageTransform`。

## 8. 文字與 CJK 字型

### 8.1 GUI 顯示

egui 預設字型不保證支援 CJK。App 啟動時必須載入：

```text
assets/fonts/NotoSansCJK-Regular.ttc
```

或使用等效 CJK 字型。

`fonts.rs` 應負責：

- 讀取字型檔。
- 注入 egui `FontDefinitions`。
- 將 CJK 字型加入 proportional 與 monospace fallback。

### 8.2 PDF 輸出

文字註解應使用 PDF annotation：

- 優先：`/Subtype /FreeText`
- 必要欄位：`/Type /Annot`、`/Subtype /FreeText`、`/Rect`、`/Contents`
- 頁面需包含 `/Annots`

文字內容應使用 UTF-16BE PDF string 或 lopdf 可正確表示 Unicode 的方式寫入。若需要高度一致的跨平台外觀，後續版本應支援嵌入 Noto Sans CJK subset font。

## 9. 圖片貼上與輸出

### 9.1 GUI 貼上

當畫布聚焦且使用者按下 `Ctrl+V`：

- 優先讀取剪貼簿圖片。
- 若沒有圖片，再讀取文字並建立文字註解。
- 貼上位置預設為目前 viewport 中心或滑鼠位置。

### 9.2 PDF 圖片結構

圖片輸出必須建立 Image XObject：

```text
/Type /XObject
/Subtype /Image
/Width n
/Height n
/ColorSpace /DeviceRGB
/BitsPerComponent 8
/Filter /DCTDecode 或 /FlateDecode
```

頁面 content stream 需追加：

```text
q
w 0 0 h x y cm
/ImN Do
Q
```

其中 `/ImN` 必須加入該頁 `/Resources/XObject`，且名稱不可與既有 resource 衝突。

## 10. 編輯模型

編輯資料分為兩層：

- 原始 PDF：不直接改動既有頁面內容。
- Edit layer：保存使用者新增的文字與圖片物件。

儲存時才將 edit layer 合併進 PDF 結構。

優點：

- GUI 操作簡單。
- 容易實作 undo / redo。
- 可避免每次拖曳都改寫 PDF object。

## 11. Command 與 Undo / Redo

所有使用者修改都應表示為 command：

```rust
pub enum Command {
    AddObject { page_index: usize, object: EditObject },
    UpdateObject { id: EditObjectId, before: EditObject, after: EditObject },
    DeleteObject { page_index: usize, object: EditObject },
}
```

規則：

- 執行 command 後推入 undo stack。
- undo 時產生反向操作並推入 redo stack。
- 使用者執行新 command 時清空 redo stack。

## 12. 儲存流程

另存 PDF 流程：

1. 複製原始 `lopdf::Document`。
2. 逐頁讀取該頁的 edit objects。
3. 將文字物件寫入 `/Annots`。
4. 將圖片物件寫入 `/Resources/XObject` 與 content stream。
5. 更新 metadata。
6. 儲存至目標路徑。
7. 重新載入輸出檔做基本驗證。

基本驗證：

- 檔案存在且大小大於 0。
- `lopdf::Document::load` 可讀回。
- 頁數與原始頁數一致。
- 新增物件所在頁具有對應 `/Annots` 或 `/XObject`。

## 13. 錯誤處理

錯誤類型應集中在 `pdf_core::error`：

```rust
pub enum PdfEditorError {
    Io(std::io::Error),
    Lopdf(lopdf::Error),
    Pdfium(String),
    Image(image::ImageError),
    Clipboard(String),
    InvalidPage,
    UnsupportedEncryptedPdf,
}
```

GUI 顯示錯誤時應使用使用者可理解文字，例如：

- 無法載入 Pdfium runtime。
- PDF 已加密，目前版本不支援。
- 剪貼簿中沒有可貼上的圖片或文字。
- 儲存失敗，請確認目的地是否可寫入。

## 14. Windows 發佈規格

release 目錄建議：

```text
pdf-editor-win64/
├── pdf_gui.exe
├── pdfium.dll
├── assets/
│   └── fonts/
│       └── NotoSansCJK-Regular.ttc
├── README.md
└── LICENSES/
```

發佈注意事項：

- 需確認 Pdfium 與字型授權。
- 需測試路徑含中文與空白。
- App 不應依賴開發機上的絕對路徑。
- 所有 assets 路徑應相對於 exe 所在目錄解析。

## 15. 測試規格

### 單元測試

- PDF 與螢幕座標互轉。
- resource name 去重。
- edit layer 增刪改。
- command undo / redo。
- Unicode PDF string 寫入。

### 整合測試

- 載入測試 PDF。
- 新增中文 FreeText annotation。
- 插入 PNG / JPEG 圖片。
- 另存並重新讀取。
- 驗證頁數與新增 PDF 結構。

### 手動相容性測試

輸出檔需至少用以下 App 開啟：

- Adobe Acrobat Reader
- Google Chrome
- Microsoft Edge
- SumatraPDF

測試內容：

- 中文、日文註解可見。
- 圖片位置正確。
- 原 PDF 內容未消失。
- 頁面旋轉與縮放時視覺位置合理。

## 16. 第一版成功標準

第一版完成時，使用者應能：

1. 開啟一份含中文或日文的 PDF。
2. 正確瀏覽與縮放頁面。
3. 新增一段中文文字註解。
4. 從 Windows 剪貼簿貼上一張圖片。
5. 將結果另存為 PDF。
6. 用其他 PDF App 開啟並看到相同內容。
