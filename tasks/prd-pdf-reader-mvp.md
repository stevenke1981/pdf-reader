# PRD: PDF Reader MVP (Windows)

## Introduction
建立一個以 Rust 實作、Windows 優先的輕量 PDF 檢視與編輯桌面應用程式。核心能力為：可靠顯示含 CJK 的 PDF、基本縮放翻頁、文字註解（可儲存為標準 PDF 註解）、以及非破壞式另存新檔。

本 PRD 定義從目前基礎狀態（US-001~US-005 已完成）到第一個可用 MVP 的完整需求。

## Goals
- 讓使用者能在 Windows 上順暢檢視含中文、日文的 PDF
- 提供基本的文字註解功能，並以標準 PDF `/Annots` 結構輸出，可被 Adobe Acrobat、Chrome、Edge 正確顯示
- 實作非破壞式儲存（預設另存新檔）
- 優先完成真實的 pdfium 頁面渲染，取代目前的 placeholder

## Scope (MVP 範圍)
**包含：**
- 真實 pdfium-render 頁面渲染（含 CJK 支援）
- 基本 PDF 檢視（翻頁、縮放、適合頁面/寬度）
- 文字註解的新增、編輯、移動、刪除
- 編輯層與 PDF 座標系統的正確轉換
- 將文字註解寫回標準 PDF 結構
- 另存新檔（非破壞式）

**明確排除（Non-Goals）：**
- 圖片貼上與 Image XObject（M4 之後再做）
- 複雜向量繪圖工具
- 表單填寫、數位簽章
- 跨平台（macOS / Linux）作為第一優先（Windows 為主）
- 大型 PDF 的記憶體最佳化與分頁快取（後續優化）

## User Stories

### US-006: Replace placeholder rendering with real Pdfium
**Description:** As a user, I want to see the actual content of PDF pages (including CJK text) instead of white placeholders.

**Acceptance Criteria:**
- pdfium-render 真正呼叫 Pdfium 進行渲染
- 支援 Windows 系統字型與常見內嵌 CJK 字型
- 渲染結果正確反映頁面旋轉與 MediaBox
- 在 pdf_gui 中可正常顯示真實內容
- Typecheck + clippy -D warnings 通過

### US-007: Improve rendering performance and quality
**Description:** As a user, I want smooth zooming and panning without excessive lag or quality loss when viewing real rendered pages.

**Acceptance Criteria:**
- 實作簡單的渲染快取機制（至少當前頁 + 鄰近頁）
- 支援不同 zoom 等級下的合理品質
- 縮放操作時不閃爍
- 基本效能測試或手動驗證可接受

### US-008: Basic annotation toolbar and text tool
**Description:** As a user, I want to select a "Text" tool and click on the PDF page to start typing a text annotation.

**Acceptance Criteria:**
- 工具列出現「文字註解」工具
- 點擊畫布後出現文字輸入框
- 輸入後按 Enter 或點擊其他地方確認新增
- 註解立即顯示在畫布上（使用當前編輯層）

### US-009: Select, move, and delete text annotations
**Description:** As a user, I want to click on existing text annotations to select them, then drag to move or press Delete to remove.

**Acceptance Criteria:**
- 滑鼠點擊可選取單一註解（視覺反饋）
- 拖曳選取的註解可移動位置
- Delete / Backspace 可刪除選取的註解
- 移動後編輯層正確更新

### US-010: Edit text annotation content
**Description:** As a user, I want to double-click a text annotation to edit its content.

**Acceptance Criteria:**
- Double-click 開啟編輯狀態
- 可修改文字內容
- 確認後更新顯示與編輯層資料

### US-011: Per-page edit layer persistence in memory
**Description:** As a developer, I want the edit layer to correctly isolate annotations per page even when the user flips pages.

**Acceptance Criteria:**
- 翻頁後回到原頁面，之前新增的註解依然存在
- 不同頁面的註解互不干擾
- 關閉檔案時記憶體中的編輯資料可被正確釋放

### US-012: Coordinate system conversion between PDF and screen
**Description:** As a developer, I want robust helpers that correctly convert between PDF coordinates (bottom-left, Y up) and screen coordinates (top-left, Y down) at any zoom level.

**Acceptance Criteria:**
- 所有註解放置、移動、渲染時使用正確的座標轉換
- 放大縮小後註解位置與大小仍正確對應 PDF 頁面
- 有單元測試覆蓋主要轉換情境

### US-013: Export text annotations to standard PDF structure
**Description:** As a user, I want to save the PDF with my text annotations so that other PDF readers can see them.

**Acceptance Criteria:**
- 使用 lopdf 在正確頁面新增 `/Annots` 陣列
- 文字註解以 FreeText annotation 形式寫入
- 儲存後用 Adobe Acrobat / Chrome / Edge 開啟可看到註解
- 不破壞原始 PDF 的其他內容

### US-014: Non-destructive save (Save As by default)
**Description:** As a user, I want the application to default to "另存新檔" instead of overwriting the original file.

**Acceptance Criteria:**
- 提供「另存新檔」功能
- 預設行為為另存而非覆蓋
- 儲存時保留原始 PDF 的 Metadata，並更新 Producer / ModDate
- 基本結構檢查通過後才寫檔

### US-015: Windows file dialog integration
**Description:** As a user, I want native Windows file open / save dialogs instead of manual path input.

**Acceptance:** 
- 使用 rfd 或原生方式整合檔案對話框（需評估依賴）
- 可透過對話框開啟 PDF 與選擇儲存路徑
- 錯誤處理完善

### US-016: Pdfium runtime detection and friendly error
**Description:** As a user on Windows, I want clear guidance when pdfium.dll is missing instead of cryptic crash.

**Acceptance Criteria:**
- 啟動時檢查 pdfium runtime 是否可用
- 缺少時顯示友善提示與下載/放置說明
- 不會直接 panic

### US-017: Basic undo / redo for annotations
**Description:** As a user, I want to undo the last annotation action (add / move / delete).

**Acceptance Criteria:**
- 實作簡單的 Command 模式或歷史堆疊
- 支援至少一層 Undo / Redo
- 與編輯層正確同步

## Functional Requirements
- FR-1: 必須使用 pdfium-render 進行真實頁面渲染
- FR-2: 所有文字註解必須以標準 PDF 註解結構輸出
- FR-3: 儲存必須為非破壞式（預設另存新檔）
- FR-4: 必須正確處理 PDF 與螢幕座標轉換
- FR-5: 應用程式必須能在缺少 pdfium.dll 時給出明確錯誤

## Non-Functional Requirements
- 渲染與互動在一般 Windows 機器上應有可接受的流暢度
- 輸出 PDF 必須可被主流閱讀器正確開啟
- 程式碼維持高可維護性，核心邏輯與 GUI 嚴格分離

## Technical Considerations
- 繼續使用現有技術棧：egui/eframe + pdfium-render + lopdf
- 保持 pdf_core 完全不依賴 GUI crate
- Windows 為主要支援平台，pdfium.dll 處理是關鍵風險
- 純 Rust 實現（避免引入過多 C/C++ 綁定）

## Success Metrics
- 使用者可開啟含 CJK 的 PDF 並看到正確渲染結果
- 新增的文字註解在儲存後可用 Adobe Acrobat 看到
- 沒有覆蓋原始檔案的意外發生
- 所有 Ralph stories 通過完整驗證（fmt + check + test + clippy -D）

## Open Questions
- 文字註解的預設字型與樣式要如何設計（先用簡單內建還是載入 CJK 字型）？
- Undo/Redo 的深度要做到多少才算 MVP 足夠？
- 是否要在 MVP 就處理大型 PDF 的記憶體問題？

---

**此 PRD 將作為下一階段 Ralph 執行的基礎。**
所有後續故事將從此 PRD 拆解並轉入新的 `scripts/ralph/prd.json`。
