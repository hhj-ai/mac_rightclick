# macOS Right-Click Enhancer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 用 Rust 实现一个轻量 macOS Finder 右键增强工具，安装 Open Terminal/Claude Code/Codex/OpenCode here 以及 WPS 新建文件相关菜单，并在本机验证后推送到 GitHub。

**Architecture:** 使用 Rust CLI 生成 `~/Library/Services/*.workflow` Automator Quick Action；Finder 右键通过 macOS Services/Quick Actions 调用已安装的 Rust 二进制。Rust 负责安装/卸载/诊断、解析 Finder 传入路径、打开终端或 CLI、创建 WPS 相关文件模板。

**Tech Stack:** Rust std-only CLI, macOS Automator workflow, AppleScript Terminal integration, local WPS Office metadata.

---

## 用户目标

- 在 macOS 原有 Finder 右键中增加：
  - Open Terminal Here
  - Open Claude Code (CLI) Here
  - Open Codex (CLI) Here
  - Open OpenCode (CLI) Here
  - WPS 相关新建文件菜单
- 用 Rust 写，保持轻量。
- 在本地跑通。
- 上传到 GitHub：`https://github.com/hhj-ai/mac_rightclick.git`

## 项目约束

- 仓库初始状态只有 `.git`，没有 `AGENTS.md`、`CLAUDE.md`、`README.md`、`CONTRIBUTING.md` 或 `docs/`。
- 全局指令要求中文沟通，代码标识符和命令保持英文。
- 全局指令要求创建并持续更新 `plan.md`，记录真实执行历史、变更、验证和风险。
- macOS 不允许普通 CLI 直接注入 Finder 顶层右键菜单；轻量方案采用 Automator Quick Action/Services。菜单可能显示在 Finder 右键的 “Quick Actions” 或 “Services” 区域，具体位置由 macOS 控制。

## 当前项目结构

```text
mac_rightclick/
├── .git/
└── plan.md
```

## 已确认环境

- `rustc 1.92.0`
- `cargo 1.92.0`
- 本机安装了 `/Applications/wpsoffice.app`
- WPS `Info.plist` 中确认了常见文档类型，包括 `doc/docx/wps/wpt`、`xls/xlsx/et/ett`、`ppt/pptx/dps/dpt`、`pdf/ofd` 等。

## 计划步骤

- [ ] 创建 Rust 项目骨架和测试。
- [ ] 先写失败测试，覆盖服务定义、workflow 生成、路径解析、WPS 模板生成和 WPS 类型清单。
- [ ] 实现 CLI：
  - `install`
  - `uninstall`
  - `doctor`
  - `list-services`
  - `wps-types`
  - `run <action>` 内部供 workflow 调用
- [ ] 生成 Automator `.workflow` 包，安装到 `~/Library/Services`。
- [ ] 实现 Terminal/CLI 打开逻辑：
  - folder 直接使用
  - file 使用 parent directory
  - 无参数时尝试读取 Finder 当前窗口位置
- [ ] 实现 WPS 新建文件：
  - `.docx`
  - `.xlsx`
  - `.pptx`
  - `.pdf`
  - `.txt`
- [ ] 本地验证：
  - `cargo test`
  - `cargo fmt --check`
  - `cargo clippy`
  - `cargo build --release`
  - `cargo run -- install`
  - `cargo run -- doctor`
  - 抽样执行 `run` 子命令创建文件
- [ ] 提交并推送 GitHub。

## 风险和未知

- Finder 右键菜单位置由 macOS 控制，Automator Quick Action 不能保证顶层显示。
- Terminal/CLI 打开依赖 Terminal.app 和用户 PATH；`claude`、`codex`、`opencode` 缺失时 `doctor` 应提示。
- WPS 原生 `.wps/.et/.dps` 格式不适合轻量手写模板；首版优先生成通用且有效的 OpenXML `.docx/.xlsx/.pptx`、PDF 和 TXT。
- GitHub 推送依赖本机 git 凭据。

## 执行记录

- 2026-07-07：检查仓库，确认为空项目，仅有 `.git`。
- 2026-07-07：确认远端 `origin` 指向 `https://github.com/hhj-ai/mac_rightclick.git`。
- 2026-07-07：确认本机 Rust 工具链可用。
- 2026-07-07：检查 `/Applications/wpsoffice.app/Contents/Info.plist`，确认 WPS 支持的文档类型范围。
- 2026-07-07：创建 `Cargo.toml`、`src/lib.rs`、`src/main.rs` 和集成测试，先覆盖服务定义、workflow plist、路径解析、WPS 模板和 WPS 类型清单。
- 2026-07-07：运行 `cargo test`，按预期失败；失败原因是 `src/actions.rs`、`src/services.rs`、`src/templates.rs`、`src/wps.rs` 尚未实现。
- 2026-07-07：实现 `actions/services/templates/wps` 核心模块；`cargo test` 通过 7 个集成测试。
- 2026-07-07：新增 CLI 测试，先确认 `main` 占位实现导致 4 个 CLI 测试失败，再实现 `install/uninstall/doctor/list-services/wps-types/run`。
- 2026-07-07：新增稳定 helper 安装测试，先确认缺少 `install_helper_binary` 失败，再实现复制当前二进制到 `~/Library/Application Support/mac-rightclick/mac-rightclick`，workflow 指向该稳定路径。
- 2026-07-07：运行完整 `cargo test`，11 个集成测试全部通过。
- 2026-07-07：新增 `.gitignore`、`README.md`、`LICENSE`；README 记录安装、卸载、诊断、WPS 类型来源和 macOS Quick Action 菜单位置限制。
- 2026-07-07：运行 `cargo fmt --check`，发现格式差异；执行 `cargo fmt` 后重新验证通过。
- 2026-07-07：运行 `cargo clippy --all-targets -- -D warnings`，通过。
- 2026-07-07：运行完整 `cargo test`，11 个集成测试全部通过。
- 2026-07-07：运行 `cargo build --release`，release 构建通过。
- 2026-07-07：运行 `./target/release/mac-rightclick install`，成功复制 helper 到 `~/Library/Application Support/mac-rightclick/mac-rightclick` 并安装 9 个 Finder workflow 到 `~/Library/Services`。
- 2026-07-07：运行安装后的 `doctor`，确认 9 个 workflow 均存在，`claude`、`codex`、`opencode`、`/Applications/wpsoffice.app` 均可找到。
- 2026-07-07：对已安装 workflow 的 `document.wflow` 执行 `plutil -lint`，9 个 plist 均为 OK。
- 2026-07-07：用安装后的 helper 在临时目录创建 `.docx/.xlsx/.pptx/.pdf/.txt`，文件均生成，三个 OpenXML 文件通过 `unzip -t`。
- 2026-07-07：用 `automator -i <临时目录> ~/Library/Services/MRC\ -\ New\ Text\ File.workflow` 执行已安装 workflow，成功创建 `Untitled Text.txt`。
- 2026-07-07：提交 `da510a0 feat: add macOS right-click enhancer`，并推送到 `https://github.com/hhj-ai/mac_rightclick` 的 `main` 分支。
- 2026-07-07：通过 `gh repo view` 确认远端仓库已非空，默认分支为 `main`。
- 2026-07-07：最终验证阶段重新运行 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`cargo build --release`，均通过。
- 2026-07-07：最终验证阶段重新运行安装后 helper 的 `doctor`、9 个 workflow 的 `plutil -lint`、`automator -i <临时目录> MRC - New Text File.workflow`，均通过。
- 2026-07-07：实际调用安装后的 `run open-terminal <临时目录>`，Terminal 返回新 tab/window 引用，说明 Terminal AppleScript 路径可执行。未自动启动 `claude/codex/opencode` 交互会话，避免占用用户终端；这三项共享同一 Terminal 打开路径，`doctor` 已确认 CLI 均存在。
