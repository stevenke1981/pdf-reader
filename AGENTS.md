# AGENTS.md

本文件給 OpenCode / Grok build model / 其他程式代理使用。任何代理在 `D:\pdf-reader` 工作時，都必須先讀取並遵守本文件、`plan.md` 與 `spec.md`。

## 必讀文件與優先順序

開始實作前必須閱讀：
1. `plan.md`
2. `spec.md`
3. 本 `AGENTS.md`

## OpenCode Skills

本專案提供 project-local OpenCode skills：

1. `.opencode/skills/prd/SKILL.md`：建立 Product Requirements Document。
2. `.opencode/skills/ralph/SKILL.md`：把 PRD 轉為 Ralph `prd.json`，並用 OpenCode 逐一實作 user stories。

使用 OpenCode / Grok build model 時，若任務涉及需求拆解、PRD、長任務自動迭代或 `prd.json`，必須先載入對應 skill。Ralph 執行狀態放在 `scripts/ralph/`；每次迭代只完成一個 story，通過檢查後才可標記 `passes: true`。

文件衝突時優先順序：
1. 使用者最新明確指示
2. `AGENTS.md`
3. `spec.md`
4. `plan.md`

## 程式碼探索規則

本專案使用 codebase-memory-mcp 維護知識圖。做程式碼探索時**優先使用圖工具**，不要一開始就用全文 grep。

優先順序：
1. `search_graph`：尋找 function、class、variable
2. `trace_call_path`：追蹤呼叫關係
3. `get_code_snippet`：讀取指定原始碼
4. `get_architecture`：高階架構摘要
5. `query_graph`：複雜關係查詢

只有在以下情況才改用 `rg` / grep / glob：
- 搜尋字串常數、錯誤訊息、設定值
- 搜尋非程式碼檔案（Markdown、Cargo.toml、PowerShell）
- MCP 圖工具沒有足夠結果

## 驗證要求

每個實作階段至少執行：
```powershell
cargo fmt --all
cargo check --workspace
cargo test --workspace
```

若加入 clippy 設定：
```powershell
cargo clippy --workspace --all-targets -- -D warnings
```

## 任務完成回報格式

每次完成任務時必須回報：
- 修改了哪些檔案
- 完成了哪些功能
- 執行了哪些驗證指令與結果
- 哪些限制或 TODO 仍存在

如果某項驗證無法執行，必須明確說明原因，不要假裝已通過。

## 開發原則

- 小步提交式開發：每次變更都應該能被 `cargo check` 驗證。
- 不要只寫 stub。若先放 stub，必須標明 TODO，且不得宣稱功能已完成。
- 詳細技術選型、crate 設計、PDF 輸出規則、座標系統、CJK 字型要求、開發里程碑見 `plan.md` 與 `spec.md`。

## Commit Attribution

AI 產生的 commit 必須包含：
```
Co-Authored-By: <模型名稱與歸屬，例如 Claude Sonnet 4 或 Grok Build>
```

## 目前專案狀態

僅有規劃文件（plan.md、spec.md、AGENTS.md）。尚未建立 Cargo workspace、crates 或任何 Rust 原始碼。

意圖的專案結構與 M0-M6 里程碑詳見 `plan.md`。
