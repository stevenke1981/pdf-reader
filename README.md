# pdf-reader (M0 skeleton)

Windows 優先的 Rust PDF 檢視/輕量編輯器（開發中）。

## 目前狀態

- M0 完成：Cargo workspace + 兩個 crate 骨架 + 最小 eframe 空白視窗。
- 可執行 `cargo run -p pdf_gui` 開啟標題 "PDF Reader (M0)" 的原生視窗。
- 無實際 PDF 功能（見下方里程碑）。

## 快速開始（開發機）

```powershell
# 第一次
cargo check --workspace

# 執行 GUI（M0 空白視窗）
cargo run -p pdf_gui
```

## 開發規則

**強制** 先閱讀（任何代理 / 開發者）：

1. `plan.md`（里程碑、技術選型、風險）
2. `spec.md`（詳細規格、資料模型、PDF 規則）
3. `AGENTS.md`（代理工作守則、驗證指令、回報格式）

驗證指令（每次變更後執行）：
```powershell
cargo fmt --all
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

詳細見 `AGENTS.md` 與 `plan.md`。

## 下一步

M1：PDF 載入 + Pdfium 渲染（見 plan.md）。
