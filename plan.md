# macOS Right-Click Enhancer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 用 Rust 实现一个轻量 macOS Finder 右键增强工具，安装 Open Terminal/Claude Code/Codex/OpenCode here 以及 WPS 新建文件相关菜单，并在本机验证后推送到 GitHub；后续按用户反馈改成可注册 Finder Sync Extension 的 `.app`。

**Architecture:** 第一版使用 Rust CLI 生成 `~/Library/Services/*.workflow` Automator Quick Action；用户反馈 Finder 里看不到任何显示后，改为 `.app` 内嵌 Finder Sync Extension。Swift 只作为 macOS app/appex 系统壳，Rust helper 继续负责实际动作、路径解析、Terminal/CLI 打开和 WPS 文件生成。

**Tech Stack:** Rust std-only CLI, Swift/AppKit containing app, Swift FinderSync extension, AppleScript Terminal integration, local WPS Office metadata, pluginkit.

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
- 2026-07-07 新约束：用户当前在 Finder 里看不到任何显示，要求“写成 app”，并要求参考右键助手类应用的做法。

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

- [x] 创建 Rust 项目骨架和测试。
- [x] 先写失败测试，覆盖服务定义、workflow 生成、路径解析、WPS 模板生成和 WPS 类型清单。
- [x] 实现 CLI：
  - `install`
  - `uninstall`
  - `doctor`
  - `list-services`
  - `wps-types`
  - `run <action>` 内部供 workflow 调用
- [x] 生成 Automator `.workflow` 包，安装到 `~/Library/Services`。
- [x] 实现 Terminal/CLI 打开逻辑：
  - folder 直接使用
  - file 使用 parent directory
  - 无参数时尝试读取 Finder 当前窗口位置
- [x] 实现 WPS 新建文件：
  - `.docx`
  - `.xlsx`
  - `.pptx`
  - `.pdf`
  - `.txt`
- [x] 本地验证：
  - `cargo test`
  - `cargo fmt --check`
  - `cargo clippy`
  - `cargo build --release`
  - `cargo run -- install`
  - `cargo run -- doctor`
  - 抽样执行 `run` 子命令创建文件
- [x] 提交并推送 GitHub。
- [ ] 新增 `.app` 打包：
  - `MacRightClick.app`
  - `MacRightClick.app/Contents/MacOS/mac-rightclick` Rust helper
  - `MacRightClick.app/Contents/PlugIns/MacRightClickFinderSync.appex`
- [ ] Finder Sync Extension 返回右键菜单并调用 Rust helper：
  - Open Terminal Here
  - Open Claude Code Here
  - Open Codex Here
  - Open OpenCode Here
  - New WPS Writer/Spreadsheet/Presentation/PDF/Text
- [ ] 新增 `build-app`、`install-app`、`uninstall-app`、`doctor` 的 app/pluginkit 诊断。
- [ ] 本机安装 app 到 `/Applications/MacRightClick.app`，注册/启用 extension，验证 `pluginkit` 能看到 extension。
- [ ] 更新 README，提交并推送 GitHub。

## 风险和未知

- Finder 右键菜单位置由 macOS 控制，Automator Quick Action 不能保证顶层显示。
- Finder Sync Extension 也需要用户在 `System Settings -> General -> Login Items & Extensions -> Extensions -> Finder` 中启用；可尝试 `pluginkit -e use -i <bundle id>`，但最终仍受系统设置控制。
- Finder Sync Extension 只对 `directoryURLs` 监控范围生效；为了接近“全局右键助手”，首版 app extension 会监控 `/`、`$HOME` 和 `/Volumes`。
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
- 2026-07-07：用户反馈 Finder 里“看不到任何显示”，要求改成 app，并要求搜索右键助手做法。
- 2026-07-07：联网核对 Apple Finder Sync 文档：Finder Sync Extension 可通过 `menuForMenuKind:` 为 Finder 项目、目录背景、侧边栏和工具栏菜单返回自定义 `NSMenu`；`targetedURL` 和 `selectedItemURLs` 只在菜单构建或菜单 action 中可靠。
- 2026-07-07：核对 App Store “Context Menu” 描述：这类右键助手实现为 Finder extension，用户需要在系统 Extensions 中启用；找不到菜单时通常需要检查 extension 是否启用、路径是否加入偏好、重新开关 extension 或重启 Finder。
- 2026-07-07：核对 `pluginkit` 资料：Finder extension 可用 `pluginkit -m` 查看，用 `pluginkit -e use -i <bundle id>` 尝试启用。
- 2026-07-07：检查本机状态：`~/Library/Services` 下 9 个 MRC workflow 仍存在，但 `pluginkit -m | rg -i 'mac-rightclick|mrc|rightclick'` 无输出，说明当前实现不是 Finder extension，系统 Extensions 中不会有可启用项。
- 2026-07-07：确认本机有 `Xcode 16.4`、`swiftc Apple Swift 6.1.2` 和 macOS 15.5 SDK；Xcode 内置 Finder Sync Extension 模板，包含 Swift `FIFinderSync` 子类和 `NSExtensionPointIdentifier = com.apple.FinderSync` 关键 plist。
- 2026-07-07：新增 `tests/app_bundle.rs`，先确认缺少 `app_bundle` 模块导致测试失败；随后实现 app/appex Info.plist、bundle layout、Swift AppKit shell 和 Swift FinderSync shell。
- 2026-07-07：新增 CLI 测试，先确认 help/doctor 缺少 app/Finder extension 信息失败；随后实现 `build-app`、`install-app`、`uninstall-app` 和 `doctor` 的 app/pluginkit 输出。
- 2026-07-07：修正一次实现失误：`finder_sync_source()` 的 Rust raw string 结束符位置错误，导致打包函数被放进字符串；检查 `src/app_bundle.rs` 行号后移动结束符，`cargo test --test cli` 和完整 `cargo test` 通过。
- 2026-07-07：新增 `script/build_and_run.sh` 和 `.codex/environments/environment.toml`，按 macOS app 技能要求提供统一 build/run 入口。
- 2026-07-07：首次 `./script/build_and_run.sh --verify` 成功生成 `dist/MacRightClick.app`；`plutil`、`file`、`codesign` 检查 app/appex 结构正常。
- 2026-07-07：首次 `install-app` 安装到 `~/Applications/MacRightClick.app` 后，`pluginkit` 查不到 extension。系统化调试发现同一 bundle 复制到 `/Applications/MacRightClick.app` 并执行 `lsregister -f` 后，`pluginkit -m -A -D -v -p com.apple.FinderSync` 能列出 `com.hhjai.macrightclick.findersync`。根因是 Finder/PlugInKit 对 Finder Sync Extension 的发现依赖 LaunchServices 记录和标准 `/Applications` 安装位置，`~/Applications` 不稳定。
- 2026-07-07：将默认安装路径改为 `/Applications/MacRightClick.app`，并在 `install_app_bundle` 中先执行 LaunchServices `lsregister -f` 再执行 `pluginkit -a/-e use`。
- 2026-07-07：发现 Finder 能发现 extension 但进程立即退出，日志报 `NSCocoaErrorDomain Code=4097`。对照 WPS extension 的 `nm`/`otool` 结果，确认 WPS 使用 Foundation 的 `_NSExtensionMain` 入口，而手工 `swiftc` 产物只有 Swift `_main`，导致 appex 启动后退出。
- 2026-07-07：为 FinderSync Swift 编译增加 `-parse-as-library -Xlinker -e -Xlinker _NSExtensionMain`，新增测试锁定该编译参数；重新构建后 `nm` 显示 `_NSExtensionMain`，Finder 重启后 `pgrep` 可看到 `MacRightClickFinderSync` 进程，日志出现 `MacRightClick FinderSync launched from /Applications/MacRightClick.app/...`。
- 2026-07-07：修正签名细节：使用 Apple Development 身份签名；appex 单独签入 sandbox entitlements；外层 app 不再用 `codesign --deep` 重签嵌套 appex，避免剥掉 entitlements。
- 2026-07-07：最终 app 安装验证：`/Applications/MacRightClick.app` 可启动，`MacRightClickFinderSync` 由 Finder 拉起，`doctor` 显示 `pluginkit: + com.hhjai.macrightclick.findersync(0.2.0)`，旧 `~/Library/Services/MRC -*.workflow` 均已移除。
- 2026-07-07：更新 README，默认安装方式改为 `install-app`，说明 System Settings 中启用 `MacRightClickFinderSync` 的路径和 `pluginkit` 检查命令。
- 2026-07-07：发现 `build_and_run --verify` 打开的 `dist/MacRightClick.app` 也会被 PlugInKit 记录，造成开发版和 `/Applications` 版重复；在 `install_app_bundle` 中对源 `dist` appex 执行 `pluginkit -r`，重新安装后 `pluginkit -m -A -D -v -p com.apple.FinderSync` 只显示 `/Applications/MacRightClick.app` 这一份。
- 2026-07-07：最终验证重新运行 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`，均通过。完整测试包含 7 个 app bundle 测试、6 个 CLI 测试和既有 actions/services/templates/wps 测试。
- 2026-07-07：用户反馈“还是不显示”且电脑里像是装了两次。重新取证发现磁盘上同时存在 `/Applications/MacRightClick.app`、`~/Applications/MacRightClick.app` 和项目 `dist/MacRightClick.app`，其中 PlugInKit 只注册 `/Applications` 这一份，但仍有一个从 `dist` 启动的旧 app 进程；这会让系统设置/LaunchServices 看起来像装了两次。
- 2026-07-07：为重复安装问题新增测试和实现：`install-app` 在替换 `/Applications/MacRightClick.app` 前停止目标 app/appex 进程，安装后停止并删除 `dist/MacRightClick.app` 和旧 `~/Applications/MacRightClick.app`，同时注销这些路径下的 FinderSync appex。`doctor` 新增 `legacy user app` 和 `development app` 状态输出。
- 2026-07-07：重新运行 `cargo build --release && ./target/release/mac-rightclick install-app` 后，`find /Applications ~/Applications ./dist` 只剩 `/Applications/MacRightClick.app`；`pluginkit -m -A -D -v -p com.apple.FinderSync` 只显示 `/Applications/MacRightClick.app/Contents/PlugIns/MacRightClickFinderSync.appex`。
- 2026-07-07：为“不显示”继续加 FinderSync 日志，记录 `menu(for:)` 被请求和实际 helper action 参数。实时日志确认 Finder 能发现并加载 `com.hhjai.macrightclick.findersync`，且 `FinderSync.init()` 被执行。
- 2026-07-07：发现真正的菜单不显示根因：FinderSync 运行在 sandbox 中，`NSHomeDirectory()` 和 `FileManager.default.urls(for:in:)` 返回 `/Users/huanghaojie/Library/Containers/com.hhjai.macrightclick.findersync/Data/...` 容器目录，而不是真实用户目录；因此用户在真实 Desktop/Downloads 等位置右键时不匹配监控目录。
- 2026-07-07：修复 sandbox home 问题：FinderSync Swift 源码改为通过 `getpwuid(getuid())` 获取登录用户真实 home，并显式监控 `/Users/huanghaojie`、`Desktop`、`Documents`、`Downloads`、iCloud Drive 根目录、常见媒体目录和 `/Volumes` 下各挂载卷；代码中保留短注释说明 sandbox 下 `NSHomeDirectory()` 会变成容器路径。
- 2026-07-07：重新安装后实时日志显示 `MacRightClick monitoring /, /Users/huanghaojie, /Users/huanghaojie/Desktop, /Users/huanghaojie/Documents, /Users/huanghaojie/Downloads, ...`，确认已监控真实用户目录。30 秒菜单请求监听未捕获 `MacRightClick menu requested`，说明监听窗口内没有触发 Finder 的右键菜单请求；后续验证应在 Finder 的真实目录视图中右键，不要在 `Recents`、搜索结果或侧边栏项本身验证。
- 2026-07-07：补充修正 FinderSync 无 selected/targeted URL 时的 fallback，避免再落回 sandbox `NSHomeDirectory()`；fallback 改为真实用户 home。
- 2026-07-07：最终验证本轮修复：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 均通过；重新执行 `cargo build --release && ./target/release/mac-rightclick install-app` 后，`./target/release/mac-rightclick doctor` 显示 `/Applications/MacRightClick.app` 存在、`~/Applications/MacRightClick.app` 不存在、`dist/MacRightClick.app` 不存在、PlugInKit 已启用 `com.hhjai.macrightclick.findersync`；实时日志显示 FinderSync 已加载并监控 `/Users/huanghaojie/...` 真实目录。
- 2026-07-07：用户反馈菜单能显示但点击无反应。系统化排查发现 FinderSync 日志已有 `MacRightClick running ...`，说明菜单 action 已触发；手动执行 `/Applications/MacRightClick.app/Contents/MacOS/mac-rightclick run new-text-file <tmp>` 成功，说明 Rust helper 本身正常。
- 2026-07-07：继续查日志发现 `open-claude`/`open-opencode` 触发的 `/usr/bin/osascript` 继承了 FinderSync sandbox，`appleeventsd` 报 `Sandboxed application ... attempted to lookup ... Terminal ... denied due to sandboxing`。根因是 FinderSync extension 中直接 `Process.run()` helper，导致 helper/osascript 在扩展 sandbox 里执行，文件写入和 Apple Events 都可能被拦截。
- 2026-07-07：按 TDD 先新增失败测试，要求 app `Info.plist` 注册 `macrightclick://` URL scheme 和 `NSAppleEventsUsageDescription`，要求 FinderSync 不再直接 `Process()`，而是通过 `NSWorkspace.shared.open` 分发 URL，要求外层 app 处理 URL 并记录 helper 退出状态。
- 2026-07-07：实现修复：FinderSync action 改为打开 `macrightclick://run?action=<action>&path=<selected>`；外层 `MacRightClick.app` 通过 Apple Event URL handler 接收动作，再由未 sandbox 的 app 侧异步运行 bundled Rust helper。手动打开 app 仍显示设置窗口；URL 调用时不显示窗口，执行完后退出。
- 2026-07-07：验证 URL 链路：`open "macrightclick://run?action=new-text-file&path=<tmp>"` 成功创建 `Untitled Text.txt`；`open "macrightclick://run?action=open-terminal&path=<tmp>"` 使 Terminal 前台打开，日志显示 `MacRightClick helper exited 0`，且不再出现 FinderSync sandbox lookup Terminal denied。
- 2026-07-07：最终验证点击无反应修复：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 均通过；已安装 `/Applications/MacRightClick.app/Contents/Info.plist` 包含 `CFBundleURLSchemes = macrightclick` 和 `NSAppleEventsUsageDescription`；PlugInKit 仍只注册 `/Applications/MacRightClick.app/Contents/PlugIns/MacRightClickFinderSync.appex`。
- 2026-07-07：按用户要求更新 README 项目介绍：删除“首版不手写”等实现过程性表述，只保留当前已实现的 WPS 新建格式；新增项目定位，说明现有右键助手多为收费且功能冗余，本项目使用 Rust 实现，面向开发者、轻量、开源免费。
