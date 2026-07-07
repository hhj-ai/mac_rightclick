# mac-rightclick

一个轻量的 macOS Finder 右键增强工具。核心逻辑用 Rust 编写，通过安装 Automator Quick Actions 到 `~/Library/Services`，在 Finder 右键菜单的 “Quick Actions” 或 “Services” 区域提供常用入口。

## 功能

- `MRC - Open Terminal Here`
- `MRC - Open Claude Code Here`
- `MRC - Open Codex Here`
- `MRC - Open OpenCode Here`
- `MRC - New WPS Writer Document`：创建 `.docx`
- `MRC - New WPS Spreadsheet`：创建 `.xlsx`
- `MRC - New WPS Presentation`：创建 `.pptx`
- `MRC - New WPS PDF`：创建 `.pdf`
- `MRC - New Text File`：创建 `.txt`

WPS 类型清单参考了本机 `/Applications/wpsoffice.app/Contents/Info.plist`。工具内置 `wps-types` 命令列出已核对的 WPS Writer、Spreadsheet、Presentation、PDF/OFD 等扩展名。原生 `.wps/.et/.dps` 等旧格式记录在清单中，但首版不手写这些私有/旧格式模板；右键新建优先使用通用且可验证的 `.docx/.xlsx/.pptx/.pdf/.txt`。

## 安装

```bash
cargo build --release
./target/release/mac-rightclick install
```

`install` 会把当前二进制复制到稳定路径：

```text
~/Library/Application Support/mac-rightclick/mac-rightclick
```

然后生成 workflow 到：

```text
~/Library/Services/
```

安装后可运行：

```bash
./target/release/mac-rightclick doctor
```

如果 Finder 没有立刻显示菜单，打开 `System Settings -> Keyboard -> Keyboard Shortcuts -> Services` 检查 `MRC - ...` 项，或重启 Finder。

## 卸载

```bash
~/Library/Application\ Support/mac-rightclick/mac-rightclick uninstall
```

## 命令

```bash
mac-rightclick --help
mac-rightclick list-services
mac-rightclick wps-types
mac-rightclick doctor
mac-rightclick run <action> [finder-path ...]
```

`run` 是 workflow 内部调用入口，也可以手动测试：

```bash
mac-rightclick run new-wps-writer ~/Desktop
mac-rightclick run open-codex ~/Projects/example
```

## 说明

macOS 不提供普通 CLI 直接注入 Finder 顶层右键菜单的稳定接口。这个项目选择更轻量、可本地安装和卸载的 Automator Quick Action 方案，因此菜单位置由 macOS 控制。
