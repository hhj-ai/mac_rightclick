# mac-rightclick

一个轻量的 macOS Finder 右键增强工具。市面上已有一些右键助手类应用，但多数是收费软件，且功能对开发者来说偏冗余。`mac-rightclick` 用 Rust 实现，聚焦开发者常用的目录打开、CLI 启动和新建文件动作，开源免费。

实际动作由 Rust helper 完成，macOS 右键菜单由 `MacRightClick.app` 内嵌的 Finder Sync Extension 提供。

## 功能

- `Open Terminal Here`
- `Open Claude Code Here`
- `Open Codex Here`
- `Open OpenCode Here`
- `Open VS Code Here`：用 VS Code 打开当前文件夹（选中文件时打开其所在文件夹）
- `New WPS Writer Document`：创建 `.docx`
- `New WPS Spreadsheet`：创建 `.xlsx`
- `New WPS Presentation`：创建 `.pptx`
- `New WPS PDF`：创建 `.pdf`
- `New Text File`：创建 `.txt`

`Open Claude Code Here`、`Open Codex Here`、`Open OpenCode Here` 会在 Terminal 中进入对应目录再启动 CLI；退出 CLI（例如按 Ctrl-C）后会回到该目录的 shell，可以继续输入命令。

`Open VS Code Here` 通过 bundle id `com.microsoft.VSCode` 启动 VS Code，不需要把 `code` 命令加入 PATH。

WPS 新建功能当前支持 `.docx/.xlsx/.pptx/.pdf/.txt`。工具内置 `wps-types` 命令，可列出已核对的 WPS Writer、Spreadsheet、Presentation、PDF/OFD 等扩展名。

## 安装 App

```bash
cargo build --release
./target/release/mac-rightclick install-app
```

`install-app` 会：

- 生成 `dist/MacRightClick.app`
- 复制到 `/Applications/MacRightClick.app`
- 注册并启用 Finder extension：`com.hhjai.macrightclick.findersync`
- 清理开发构建产物 `dist/MacRightClick.app` 和旧版 `~/Applications/MacRightClick.app`，避免系统里显示两份
- 移除旧版 Automator Services workflow，避免两套菜单混在一起
- 重启 Finder

安装后检查：

```bash
./target/release/mac-rightclick doctor
pluginkit -m -A -D -v -p com.apple.FinderSync | grep -i MacRightClick
```

如果 Finder 右键菜单还没显示，打开：

```text
System Settings -> General -> Login Items & Extensions -> Extensions
```

找到 `MacRightClickFinderSync` 并启用。启用后重启 Finder：

```bash
killall Finder
```

菜单只会出现在 Finder 的真实文件夹视图里，例如 `Desktop`、`Downloads`、`Documents` 或具体磁盘目录；`Recents`、搜索结果、侧边栏项本身这类虚拟视图通常不会触发 Finder Sync 菜单。诊断时可以看扩展日志：

```bash
/usr/bin/log stream --style compact --predicate 'process == "MacRightClickFinderSync" OR eventMessage CONTAINS[c] "MacRightClick"'
```

看到 `MacRightClick monitoring /Users/<you>/...` 表示扩展已监控真实用户目录；右键真实目录时应出现 `MacRightClick menu requested`。

首次使用 `Open Terminal Here`、`Open Claude Code Here`、`Open Codex Here` 或 `Open OpenCode Here` 时，macOS 可能会提示允许 `MacRightClick` 控制 Terminal。需要允许，否则 Terminal 类动作会被系统 Automation 权限拦截。

## 本地运行 App

```bash
./script/build_and_run.sh
./script/build_and_run.sh --verify
./script/build_and_run.sh --logs
```

Codex 的 Run action 已指向 `./script/build_and_run.sh`。

## 卸载

```bash
/Applications/MacRightClick.app/Contents/MacOS/mac-rightclick uninstall-app
```

## 命令

```bash
mac-rightclick --help
mac-rightclick build-app
mac-rightclick install-app
mac-rightclick uninstall-app
mac-rightclick doctor
mac-rightclick list-services
mac-rightclick wps-types
mac-rightclick run <action> [finder-path ...]
```

`run` 是 Finder extension 内部调用入口，也可以手动测试：

```bash
mac-rightclick run new-wps-writer ~/Desktop
mac-rightclick run open-codex ~/Projects/example
mac-rightclick run open-vscode ~/Projects/example
```

## 说明

现代 macOS 上，Finder 右键菜单扩展通常通过 Finder Sync Extension 实现；本项目采用 `.app + .appex`，避免依赖容易被系统折叠的 Automator Quick Actions/Services。
