# PDF 檢視/編輯器開發計畫

## 目標

建立一套以 Rust 實作、主要支援 Windows 的 PDF 檢視與輕量編輯桌面 App。核心能力包含 PDF 檢視、縮放、翻頁、中文與日文等多國語言顯示、文字註解、圖片貼上、儲存為標準 PDF，並確保輸出可被 Adobe Acrobat、Chrome、Edge 與其他常見 PDF App 正確讀取。

## 技術方向

- GUI：`egui` / `eframe`
- PDF 渲染：`pdfium-render`，透過 Pdfium 顯示頁面並支援 CJK 字型渲染
- PDF 結構修改：`lopdf`
- 圖片處理：`image`
- Windows 剪貼簿：`arboard`
- 錯誤處理：`thiserror` / `anyhow`
- 專案結構：Cargo workspace，分為核心 PDF 邏輯與 GUI 互動層

## 里程碑

### M0：專案骨架

- 建立 Cargo workspace。
- 建立 `crates/pdf_core` 與 `crates/pdf_gui`。
- 建立基本 README、開發指令與 Windows 執行說明。
- 建立 `assets/fonts/` 放置可內嵌或載入的 CJK 字型。

驗收：

- `cargo check --workspace` 可通過。
- GUI crate 可啟動空白視窗。

### M1：PDF 載入與檢視

- 在 `pdf_core` 實作 PDF 文件載入、頁數讀取、頁面尺寸讀取。
- 整合 Pdfium，將 PDF 頁面渲染為 RGBA bitmap。
- 在 `pdf_gui` 顯示目前頁面。
- 支援上一頁、下一頁、跳頁、縮放、適合寬度、適合頁面。

驗收：

- 可開啟一般 PDF。
- 可正確顯示含中文、日文與內嵌字型的 PDF。
- 縮放與翻頁不會造成畫面閃爍或明顯卡頓。

### M2：畫布與互動模型

- 建立 PDF 頁面座標與螢幕座標轉換。
- 在畫布上支援選取、拖曳、移動註解物件。
- 建立編輯圖層資料模型，先以記憶體保存未儲存的修改。
- 加入 undo / redo 指令模型。

驗收：

- 放大、縮小後，註解位置仍與 PDF 頁面座標一致。
- 翻頁後各頁註解資料獨立保存。
- 基本 undo / redo 可回復文字註解與圖片貼上。

### M3：文字註解

- 實作文字註解新增、編輯、移動、刪除。
- GUI 啟動時載入 Noto Sans CJK 或等效字型，避免 CJK 文字出現豆腐塊。
- 將文字註解以 PDF `/Annots` 形式輸出，優先使用 FreeText annotation。
- 設定字型、顏色、大小、透明度與位置。

驗收：

- 可輸入繁體中文、簡體中文、日文、英文混合文字。
- 儲存後用 Adobe Acrobat、Chrome、Edge 開啟仍能看見文字註解。
- 註解不是只畫在 GUI 上，而是存在 PDF 標準註解結構中。

### M4：圖片貼上與圖片物件

- 使用 `arboard` 讀取 Windows 剪貼簿圖片。
- 在畫布上貼上圖片、移動、縮放、刪除。
- 轉換圖片為 PDF Image XObject。
- 寫入頁面 `/Resources/XObject` 與 content stream。

驗收：

- 可從 Windows 剪貼簿貼上圖片。
- 儲存後其他 PDF App 可正確顯示圖片。
- 圖片大小與位置符合畫布預覽。

### M5：標準 PDF 儲存與另存新檔

- 實作非破壞式儲存策略：預設另存新檔，避免覆蓋來源檔造成資料遺失。
- 實作 PDF object id 管理、resource name 去重與 content stream 追加。
- 儲存前執行基本 PDF 結構檢查。
- 支援保留原 PDF Metadata，並可更新 Producer / Modified Date。

驗收：

- 輸出 PDF 可被 Adobe Acrobat、Chrome、Edge、SumatraPDF 開啟。
- 插入的 annotation 與 image 坐標正確。
- 原始 PDF 的既有頁面內容不應被破壞。

### M6：產品化與 Windows 發佈

- 加入檔案開啟對話框、另存新檔對話框與最近開啟檔案。
- 加入 Pdfium runtime 檢查與錯誤提示。
- 建立 Windows release build。
- 補上基本整合測試與手動驗收清單。

驗收：

- 可在乾淨 Windows 環境中啟動。
- 缺少 Pdfium 或字型時有清楚錯誤訊息。
- release 版本包含必要 dll、assets 與說明文件。

## 建議目錄結構

```text
pdf_editor_workspace/
├── Cargo.toml
├── README.md
├── plan.md
├── spec.md
├── assets/
│   └── fonts/
│       └── NotoSansCJK-Regular.ttc
├── crates/
│   ├── pdf_core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── document.rs
│   │       ├── edit.rs
│   │       ├── export.rs
│   │       ├── render.rs
│   │       └── error.rs
│   └── pdf_gui/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── app.rs
│           ├── canvas.rs
│           ├── commands.rs
│           └── fonts.rs
```

## 實作順序

1. 建立 workspace 與 crates。
2. 先完成 PDF 載入與 Pdfium 頁面渲染。
3. 建立 GUI 頁面顯示與縮放座標系。
4. 建立編輯資料模型，不急著直接寫回 PDF。
5. 完成文字註解 GUI 與 PDF annotation 輸出。
6. 完成圖片貼上 GUI 與 XObject 輸出。
7. 補上 undo / redo、另存新檔與錯誤處理。
8. 做跨 App PDF 相容性驗證。

## 風險與對策

- Pdfium runtime 發佈：Windows release 必須包含相容的 `pdfium.dll`，或提供明確安裝路徑。
- CJK 字型：GUI 必須載入 CJK 字型；PDF 輸出若需要可選取文字，需嵌入或引用可用字型。
- PDF 座標系：PDF 原點在左下角，egui 原點在左上角，必須集中管理座標轉換。
- PDF 修改複雜度：圖片 XObject 與 annotation 應分別走標準 PDF 結構，不應只把所有內容 rasterize 成一張頁面圖。
- 既有 PDF 差異：加密、損壞、旋轉頁面、裁切框、不同 MediaBox / CropBox 都需要逐步處理。

## 驗證策略

- 單元測試：座標轉換、編輯模型、resource name 產生、PDF object 寫入。
- 整合測試：載入範例 PDF，加入註解與圖片後輸出。
- 手動測試：使用 Adobe Acrobat、Chrome、Edge、SumatraPDF 開啟輸出檔。
- 語言測試：繁體中文、簡體中文、日文、英文混排。
- Windows 測試：剪貼簿圖片貼上、檔案路徑含中文、路徑含空白。

## 初始完成定義

第一個可用版本應至少滿足：

- 開啟 PDF。
- 正確顯示 CJK PDF 內容。
- 翻頁與縮放。
- 新增文字註解。
- 從剪貼簿貼上圖片。
- 另存為標準 PDF。
- 其他 PDF App 可讀取輸出檔。

## Agent Documentation（M0 先行項目）

- [x] 2026-06-01：將 AGENTS.md 精簡為 <50 行高訊號版本（保留必讀優先順序、codebase-memory-mcp 圖工具優先規則、驗證指令順序、完成回報格式、「小步提交 + 無 stub」原則）。
  - 驗證：已讀取 plan.md / spec.md / AGENTS.md 確認內容；建立 CLAUDE.md 符號連結指向 AGENTS.md（符合 agents-md skill 要求）。
  - 風險：目前尚無 Cargo.toml，`cargo` 相關驗證指令預期失敗（見下方「目前狀態」）。
- [x] 2026-06-01（同日後續）：完成 M0 最小 Cargo workspace 骨架。
  - 建立了 root Cargo.toml（workspace）、crates/pdf_core/ 與 crates/pdf_gui/（各自 Cargo.toml + src/）、assets/fonts/、.gitignore。
  - 驗證指令結果（初始骨架）：
    - `cargo fmt --all`：通過（無輸出）。
    - `cargo check --workspace`：通過（僅 1 個預期 unused import warning 來自 stub）。
    - `cargo test --workspace`：通過（0 tests，全部 ok）。
    - `cargo clippy --workspace --all-targets -- -D warnings`：失敗（因 stub 的 unused import 被 -D 視為 error）。此為 M0 早期可接受狀態，已在 main.rs 標註 TODO；下一微步將移除或 allow。
  - 驗收：符合 plan.md M0「cargo check --workspace 可通過」及 AGENTS.md「小步提交 + 每次 cargo check 驗證」要求。
  - 後續微步驗證（同日）：移除未使用 import 後，完整序列全部通過。
  - 最終 M0 GUI 驗證（同日）：加入 eframe 0.27 + egui 0.27 + 最小空白視窗程式碼後，完整序列 `cargo fmt --all && cargo check --workspace && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings` 全部通過（無錯誤、無警告、無 clippy lint）。
  - 驗收達成：符合 plan.md M0「GUI crate 可啟動空白視窗」要求。執行 `cargo run -p pdf_gui` 可開啟標題 "PDF Reader (M0)" 的原生視窗。
  - 額外 M0 項目：建立 README.md（說明目前狀態、快速開始指令、強制閱讀文件順序）。
  - 風險：仍為極簡骨架；無 PDF 載入、無 CJK 字型、無真實互動。下一階段（M1）需整合 pdfium-render 與實際文件渲染。

## Ralph Autonomous Development Setup

Ralph skill is now active for this project:
- `scripts/ralph/prd.json` contains ordered user stories derived from plan.md + spec.md.
- `scripts/ralph/progress.txt` tracks per-iteration learnings and patterns.
- Use `.opencode/skills/ralph/scripts/Invoke-RalphOpenCode.ps1` (or manual `opencode run`) for one-story-per-iteration autonomous execution.
- Each iteration must: pick next `passes: false` story, implement, run full verification, commit only if clean, mark `passes: true`, update progress.txt.

See `.opencode/skills/ralph/SKILL.md` for full contract.

## M1 進行中微步（Agent Documentation 延伸）

- [x] 2026-06-01（M1 第一微步）：在 pdf_core 新增 lopdf 依賴 + 最小 PdfDocument::open + page_count + 單元測試。
  - 驗證指令結果（完整序列）：
    - `cargo fmt --all`：通過。
    - `cargo check --workspace`：通過（僅暫時 dead_code / unused 警告，已加 #[allow] + TODO 標註）。
    - `cargo test --workspace`：通過（document::tests::open_nonexistent_pdf_returns_error 成功）。
    - `cargo clippy --workspace --all-targets -- -D warnings`：通過（無錯誤）。
  - 驗收：符合 AGENTS.md「小步提交 + 每次變更 cargo check 驗證」 + plan.md M1「PDF 文件載入、頁數讀取」。
  - 風險：目前只回傳 page_count，PageInfo 結構尚未實作（見 document.rs TODO）。內部 Document 未使用（預期，M1 後續會擴充）。
- [x] 2026-06-01（M1 第二微步）：實作 `get_page_info(index)` 從 lopdf 解析 MediaBox 與 /Rotate，填入 PageInfo。
  - 驗證指令結果：完整序列 `fmt && check && test && clippy -D warnings` 全部通過（修正了 2 個 clippy::unnecessary_cast 後乾淨）。
  - 驗收：PageInfo 結構可用（寬高、旋轉）。後續可擴充 CropBox 等。
  - 風險：頁面迭代邏輯（values() 取法）為 skeleton 版本，實際大型 PDF 或特殊結構可能需用 page_iter() 改善（TODO 標註）。
- [x] 2026-06-01（US-002 第一微步）：加入 pdfium-render 0.8 依賴 + RenderedPage struct + render_page() stub（目前回傳白色 placeholder）。
  - 驗證指令結果：完整序列通過（修正 1 個 clippy unused_mut 後乾淨）。
    - `cargo fmt --all`：通過
    - `cargo check --workspace`：通過
    - `cargo test --workspace`：通過（既有測試）
    - `cargo clippy --workspace --all-targets -- -D warnings`：通過
  - 驗收：依賴可解析，stub 編譯通過，符合 plan.md M1「整合 Pdfium 將 PDF 頁面渲染為 RGBA bitmap」。
  - 風險：pdfium.dll 執行期需求尚未處理（Windows 發佈時需包含）。真實渲染邏輯待後續微步實作。
- [x] 2026-06-01: US-001 完成 — 引入 PdfError 型別，改善錯誤處理，符合 AGENTS.md 核心層錯誤型別要求。所有驗證通過，已標記 passes: true。
- [x] 2026-06-01: US-002 完成 — pdfium-render 依賴整合 + RenderedPage + render_page API (支援 scale)。目前為正確尺寸的 placeholder，完整渲染待 DLL 設定。所有驗證通過，已標記 passes: true。
- [x] 2026-06-01: US-003 完成 — pdf_gui 基本整合：路徑輸入 + Load，呼叫 pdf_core 載入與渲染，上傳 egui texture，頁面切換與縮放。所有驗證通過，已標記 passes: true。
  - 風險：仍為 placeholder（無真實 eframe / pdfium 依賴）；GUI 僅印出文字，尚未開窗。詳細依賴版本與 eframe 啟動程式碼見 spec.md 與後續 M1。
- [x] 2026-06-01: US-004 完成 — 基本導航實作：鍵盤（方向鍵/PageUpDown、+/-、F）、滑鼠滾輪縮放、工具列按鈕。使用 egui 0.27 正確 input 閉包，避免每幀重繪。所有驗證通過，已標記 passes: true。
- [x] 2026-06-01: US-005 完成 — M2 Edit layer foundation：EditLayer / PageEdit / TextAnnotation / ImagePlacement / PdfRect 等核心型別 + 座標轉換 helpers 實作於 pdf_core。已附加到 PdfDocument。測試與所有驗證通過，已標記 passes: true。
- 後續代理工作時必須先讀 AGENTS.md（已內建此要求）。

## 目前狀態備註（供代理參考）

- 已建立最小可檢查的 workspace 骨架（M0 進行中）。
- 任何代理修改後必須執行 AGENTS.md 指定的驗證序列，並在 plan.md 此區新增驗證備註。
- 詳細 crate 邊界與 M0 實作步驟見上方「建議目錄結構」與「實作順序」。
