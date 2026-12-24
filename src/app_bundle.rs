use crate::error::Result;
use crate::services::{service_definitions, ServiceDefinition};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const APP_NAME: &str = "MacRightClick";
pub const APP_EXECUTABLE_NAME: &str = "MacRightClick";
pub const HELPER_EXECUTABLE_NAME: &str = "mac-rightclick";
pub const APP_BUNDLE_ID: &str = "com.hhjai.macrightclick";
pub const FINDER_EXTENSION_NAME: &str = "MacRightClickFinderSync";
pub const FINDER_EXTENSION_BUNDLE_ID: &str = "com.hhjai.macrightclick.findersync";
pub const FINDER_EXTENSION_PRINCIPAL_CLASS: &str = "FinderSync";
/// App 与 Finder 扩展的版本号统一取自 Cargo.toml。
pub const BUNDLE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppBundleLayout {
    pub app_bundle: PathBuf,
    pub app_contents: PathBuf,
    pub app_macos: PathBuf,
    pub app_plugins: PathBuf,
    pub app_executable: PathBuf,
    pub helper_executable: PathBuf,
    pub app_info_plist: PathBuf,
    pub finder_extension_bundle: PathBuf,
    pub finder_extension_contents: PathBuf,
    pub finder_extension_macos: PathBuf,
    pub finder_extension_executable: PathBuf,
    pub finder_extension_info_plist: PathBuf,
    pub finder_extension_entitlements: PathBuf,
}

pub fn bundle_layout(root: &Path) -> AppBundleLayout {
    let app_bundle = root.join(format!("{APP_NAME}.app"));
    let app_contents = app_bundle.join("Contents");
    let app_macos = app_contents.join("MacOS");
    let app_plugins = app_contents.join("PlugIns");
    let finder_extension_bundle = app_plugins.join(format!("{FINDER_EXTENSION_NAME}.appex"));
    let finder_extension_contents = finder_extension_bundle.join("Contents");
    let finder_extension_macos = finder_extension_contents.join("MacOS");

    AppBundleLayout {
        app_executable: app_macos.join(APP_EXECUTABLE_NAME),
        helper_executable: app_macos.join(HELPER_EXECUTABLE_NAME),
        app_info_plist: app_contents.join("Info.plist"),
        finder_extension_executable: finder_extension_macos.join(FINDER_EXTENSION_NAME),
        finder_extension_info_plist: finder_extension_contents.join("Info.plist"),
        finder_extension_entitlements: root.join(".build-sources").join("FinderSync.entitlements"),
        finder_extension_bundle,
        finder_extension_contents,
        finder_extension_macos,
        app_bundle,
        app_contents,
        app_macos,
        app_plugins,
    }
}

pub fn app_info_plist() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>{APP_EXECUTABLE_NAME}</string>
    <key>CFBundleIdentifier</key>
    <string>{APP_BUNDLE_ID}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>{APP_NAME}</string>
    <key>CFBundleDisplayName</key>
    <string>{APP_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleURLTypes</key>
    <array>
        <dict>
            <key>CFBundleURLName</key>
            <string>{APP_BUNDLE_ID}</string>
            <key>CFBundleURLSchemes</key>
            <array>
                <string>macrightclick</string>
            </array>
        </dict>
    </array>
    <key>CFBundleSupportedPlatforms</key>
    <array>
        <string>MacOSX</string>
    </array>
    <key>CFBundleShortVersionString</key>
    <string>{BUNDLE_VERSION}</string>
    <key>CFBundleVersion</key>
    <string>{BUNDLE_VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSAppleEventsUsageDescription</key>
    <string>MacRightClick opens Terminal to run the selected command in the Finder directory.</string>
    <key>NSPrincipalClass</key>
    <string>NSApplication</string>
</dict>
</plist>
"#
    )
}

pub fn finder_sync_info_plist() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>{FINDER_EXTENSION_NAME}</string>
    <key>CFBundleExecutable</key>
    <string>{FINDER_EXTENSION_NAME}</string>
    <key>CFBundleIdentifier</key>
    <string>{FINDER_EXTENSION_BUNDLE_ID}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>{FINDER_EXTENSION_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>XPC!</string>
    <key>CFBundleSupportedPlatforms</key>
    <array>
        <string>MacOSX</string>
    </array>
    <key>CFBundleShortVersionString</key>
    <string>{BUNDLE_VERSION}</string>
    <key>CFBundleVersion</key>
    <string>{BUNDLE_VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>LSUIElement</key>
    <true/>
    <key>NSExtension</key>
    <dict>
        <key>NSExtensionAttributes</key>
        <dict/>
        <key>NSExtensionPointIdentifier</key>
        <string>com.apple.FinderSync</string>
        <key>NSExtensionPrincipalClass</key>
        <string>{FINDER_EXTENSION_PRINCIPAL_CLASS}</string>
    </dict>
    <key>NSPrincipalClass</key>
    <string>NSApplication</string>
</dict>
</plist>
"#
    )
}

pub fn finder_sync_entitlements_plist() -> String {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>com.apple.security.app-sandbox</key>
    <true/>
    <key>com.apple.security.files.user-selected.read-write</key>
    <true/>
</dict>
</plist>
"#
    .to_string()
}

pub fn finder_sync_swiftc_args() -> Vec<&'static str> {
    vec![
        "-parse-as-library",
        "-framework",
        "Cocoa",
        "-framework",
        "FinderSync",
        "-Xlinker",
        "-e",
        "-Xlinker",
        "_NSExtensionMain",
    ]
}

pub fn app_source() -> &'static str {
    r#"import Cocoa

final class AppDelegate: NSObject, NSApplicationDelegate {
    private var window: NSWindow?
    private var handledLaunchURL = false

    func applicationWillFinishLaunching(_ notification: Notification) {
        NSAppleEventManager.shared().setEventHandler(
            self,
            andSelector: #selector(handleGetURLEvent(_:withReplyEvent:)),
            forEventClass: AEEventClass(kInternetEventClass),
            andEventID: AEEventID(kAEGetURL)
        )
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.35) {
            if !self.handledLaunchURL {
                self.showMainWindow()
            }
        }
    }

    private func showMainWindow() {
        if let window {
            window.makeKeyAndOrderFront(nil)
            NSApp.activate(ignoringOtherApps: true)
            return
        }

        NSApp.setActivationPolicy(.regular)
        NSApp.activate(ignoringOtherApps: true)

        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 640, height: 420),
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        window.title = "MacRightClick"
        window.center()
        window.contentView = makeContentView()
        window.makeKeyAndOrderFront(nil)
        self.window = window
    }

    @objc private func handleGetURLEvent(_ event: NSAppleEventDescriptor, withReplyEvent reply: NSAppleEventDescriptor) {
        guard let value = event.paramDescriptor(forKeyword: keyDirectObject)?.stringValue,
              let url = URL(string: value) else {
            NSLog("MacRightClick received invalid URL event")
            return
        }
        handledLaunchURL = true
        handleActionURL(url)
    }

    private func handleActionURL(_ url: URL) {
        guard url.scheme == "macrightclick", url.host == "run",
              let components = URLComponents(url: url, resolvingAgainstBaseURL: false) else {
            NSLog("MacRightClick ignored unsupported URL %@", url.absoluteString as NSString)
            return
        }

        let items = components.queryItems ?? []
        guard let action = items.first(where: { $0.name == "action" })?.value, !action.isEmpty else {
            NSLog("MacRightClick URL missing action")
            return
        }
        let paths = items.filter { $0.name == "path" }.compactMap { $0.value }
        runHelper(arguments: ["run", action] + paths, terminateWhenDone: window == nil)
    }

    private func makeContentView() -> NSView {
        let container = NSView()
        let stack = NSStackView()
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 14
        stack.translatesAutoresizingMaskIntoConstraints = false

        let title = NSTextField(labelWithString: "MacRightClick is installed as a Finder Extension")
        title.font = NSFont.boldSystemFont(ofSize: 20)

        let body = NSTextField(wrappingLabelWithString: """
Open System Settings -> General -> Login Items & Extensions -> Extensions -> Finder, then enable MacRightClickFinderSync if it is not already enabled.

The Finder extension adds Terminal, Claude Code, Codex, OpenCode, VS Code, and WPS new-file actions to Finder's right-click menu.
""")
        body.font = NSFont.systemFont(ofSize: 14)

        let registerButton = NSButton(title: "Register Finder Extension", target: self, action: #selector(registerExtension))
        let settingsButton = NSButton(title: "Open Extension Settings", target: self, action: #selector(openExtensionSettings))
        let finderButton = NSButton(title: "Restart Finder", target: self, action: #selector(restartFinder))

        stack.addArrangedSubview(title)
        stack.addArrangedSubview(body)
        stack.addArrangedSubview(registerButton)
        stack.addArrangedSubview(settingsButton)
        stack.addArrangedSubview(finderButton)

        container.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: container.leadingAnchor, constant: 28),
            stack.trailingAnchor.constraint(equalTo: container.trailingAnchor, constant: -28),
            stack.topAnchor.constraint(equalTo: container.topAnchor, constant: 28)
        ])
        return container
    }

    @objc private func registerExtension() {
        runTool("/usr/bin/pluginkit", ["-a", finderExtensionPath()])
        runTool("/usr/bin/pluginkit", ["-e", "use", "-i", "com.hhjai.macrightclick.findersync"])
        showMessage("Finder extension registered. If the menu still does not show, enable MacRightClickFinderSync in System Settings and restart Finder.")
    }

    @objc private func openExtensionSettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.LoginItems-Settings.extension") {
            NSWorkspace.shared.open(url)
        } else {
            NSWorkspace.shared.open(URL(fileURLWithPath: "/System/Applications/System Settings.app"))
        }
    }

    @objc private func restartFinder() {
        runTool("/usr/bin/killall", ["Finder"])
        showMessage("Finder restarted.")
    }

    private func finderExtensionPath() -> String {
        let appURL = Bundle.main.bundleURL
        return appURL.appendingPathComponent("Contents/PlugIns/MacRightClickFinderSync.appex").path
    }

    private func helperPath() -> String {
        Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/mac-rightclick").path
    }

    private func runHelper(arguments: [String], terminateWhenDone: Bool) {
        DispatchQueue.global(qos: .utility).async {
            let process = Process()
            process.executableURL = URL(fileURLWithPath: self.helperPath())
            process.arguments = arguments
            let errorPipe = Pipe()
            process.standardError = errorPipe
            var failure: String?
            do {
                try process.run()
                process.waitUntilExit()
                let errorData = errorPipe.fileHandleForReading.readDataToEndOfFile()
                let errorText = String(data: errorData, encoding: .utf8) ?? ""
                NSLog("MacRightClick helper exited %d %@", process.terminationStatus, errorText as NSString)
                if process.terminationStatus != 0 {
                    failure = errorText.trimmingCharacters(in: .whitespacesAndNewlines)
                    if failure?.isEmpty ?? true {
                        failure = "Action failed with exit code \(process.terminationStatus)."
                    }
                }
            } catch {
                NSLog("MacRightClick failed to run helper: %@", String(describing: error))
                failure = "Failed to run helper: \(error.localizedDescription)"
            }
            let failureMessage = failure
            DispatchQueue.main.async {
                if let failure = failureMessage {
                    // 动作失败时给用户可见提示，而不是只写日志。
                    NSApp.activate(ignoringOtherApps: true)
                    self.showMessage(failure)
                }
                if terminateWhenDone {
                    NSApp.terminate(nil)
                }
            }
        }
    }

    private func runTool(_ path: String, _ arguments: [String]) {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: path)
        process.arguments = arguments
        try? process.run()
        process.waitUntilExit()
    }

    private func showMessage(_ message: String) {
        let alert = NSAlert()
        alert.messageText = "MacRightClick"
        alert.informativeText = message
        alert.runModal()
    }
}

let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.run()
"#
}

/// Swift 方法名：`open-claude` -> `runOpenClaude`。
fn swift_selector_name(definition: &ServiceDefinition) -> String {
    let mut name = String::from("run");
    for part in definition.action.run_argument().split('-') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            name.extend(first.to_uppercase());
            name.push_str(chars.as_str());
        }
    }
    name
}

fn finder_sync_menu_items(definitions: &[ServiceDefinition]) -> String {
    let mut lines = String::new();
    let mut previous_group = None;
    for definition in definitions {
        if previous_group.is_some_and(|group| group != definition.group) {
            lines.push_str("        menu.addItem(NSMenuItem.separator())\n");
        }
        previous_group = Some(definition.group);
        lines.push_str(&format!(
            "        addItem(menu, title: \"{}\", selector: #selector({}(_:)))\n",
            definition.menu_title,
            swift_selector_name(definition)
        ));
    }
    lines
}

fn finder_sync_action_methods(definitions: &[ServiceDefinition]) -> String {
    definitions
        .iter()
        .map(|definition| {
            format!(
                "    @objc private func {}(_ sender: Any?) {{\n        runActionViaApp(\"{}\")\n    }}\n\n",
                swift_selector_name(definition),
                definition.action.run_argument()
            )
        })
        .collect()
}

/// Finder Sync 扩展源码；菜单项和对应的 @objc 方法由 `service_definitions()` 生成。
pub fn finder_sync_source() -> String {
    let definitions = service_definitions();
    FINDER_SYNC_TEMPLATE
        .replace("{{MENU_ITEMS}}", &finder_sync_menu_items(&definitions))
        .replace(
            "{{ACTION_METHODS}}",
            &finder_sync_action_methods(&definitions),
        )
}

const FINDER_SYNC_TEMPLATE: &str = r#"import Cocoa
import Darwin
import FinderSync

@objc(FinderSync)
class FinderSync: FIFinderSync {
    override init() {
        super.init()
        let directories = monitoredDirectories()
        FIFinderSyncController.default().directoryURLs = directories
        NSLog("MacRightClick FinderSync launched from %@", Bundle.main.bundlePath as NSString)
        NSLog("MacRightClick monitoring %@", directories.map { $0.path }.sorted().joined(separator: ", ") as NSString)
    }

    override var toolbarItemName: String {
        return "MacRightClick"
    }

    override var toolbarItemToolTip: String {
        return "MacRightClick Finder actions"
    }

    override var toolbarItemImage: NSImage {
        return NSImage(named: NSImage.actionTemplateName) ?? NSImage()
    }

    override func menu(for menuKind: FIMenuKind) -> NSMenu {
        NSLog("MacRightClick menu requested for %@", String(describing: menuKind) as NSString)
        let menu = NSMenu(title: "MacRightClick")
{{MENU_ITEMS}}        return menu
    }

{{ACTION_METHODS}}    private func addItem(_ menu: NSMenu, title: String, selector: Selector) {
        let item = NSMenuItem(title: title, action: selector, keyEquivalent: "")
        item.target = self
        menu.addItem(item)
    }

    private func monitoredDirectories() -> Set<URL> {
        let fileManager = FileManager.default
        let homeURL = realUserHomeDirectory()
        var urls: Set<URL> = [
            URL(fileURLWithPath: "/"),
            homeURL,
            URL(fileURLWithPath: "/Volumes")
        ]
        for name in ["Desktop", "Documents", "Downloads", "Movies", "Music", "Pictures"] {
            urls.insert(homeURL.appendingPathComponent(name, isDirectory: true))
        }
        urls.insert(homeURL.appendingPathComponent("Library/Mobile Documents/com~apple~CloudDocs", isDirectory: true))
        if let volumes = try? fileManager.contentsOfDirectory(
            at: URL(fileURLWithPath: "/Volumes"),
            includingPropertiesForKeys: nil,
            options: [.skipsHiddenFiles]
        ) {
            for volume in volumes {
                urls.insert(volume)
            }
        }
        return urls
    }

    private func realUserHomeDirectory() -> URL {
        // Finder Sync 在 sandbox 中运行，NSHomeDirectory() 会变成容器路径；这里取登录用户真实 home。
        if let entry = getpwuid(getuid()), let directory = entry.pointee.pw_dir {
            return URL(fileURLWithPath: String(cString: directory), isDirectory: true)
        }
        let sandboxHome = URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true)
        let path = sandboxHome.path
        if let range = path.range(of: "/Library/Containers/") {
            return URL(fileURLWithPath: String(path[..<range.lowerBound]), isDirectory: true)
        }
        return sandboxHome
    }

    private func selectedPaths() -> [String] {
        let controller = FIFinderSyncController.default()
        if let selected = controller.selectedItemURLs(), !selected.isEmpty {
            return selected.map { $0.path }
        }
        if let targeted = controller.targetedURL() {
            return [targeted.path]
        }
        return [realUserHomeDirectory().path]
    }

    private func runActionViaApp(_ action: String) {
        let paths = selectedPaths()
        NSLog("MacRightClick dispatching %@ for %@", action as NSString, paths.joined(separator: ", ") as NSString)
        var components = URLComponents()
        components.scheme = "macrightclick"
        components.host = "run"
        components.queryItems = [URLQueryItem(name: "action", value: action)] + paths.map {
            URLQueryItem(name: "path", value: $0)
        }
        guard let url = components.url else {
            NSLog("MacRightClick failed to build action URL for %@", action as NSString)
            return
        }
        NSWorkspace.shared.open(url)
    }
}
"#;

pub fn default_dist_dir() -> PathBuf {
    PathBuf::from("dist")
}

pub fn default_user_applications_dir() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(PathBuf::from(home).join("Applications"))
}

pub fn default_installed_app_path() -> Result<PathBuf> {
    Ok(PathBuf::from("/Applications").join(format!("{APP_NAME}.app")))
}

pub fn legacy_user_installed_app_path() -> Result<PathBuf> {
    Ok(default_user_applications_dir()?.join(format!("{APP_NAME}.app")))
}

pub fn finder_extension_bundle_path(app_bundle: &Path) -> PathBuf {
    app_bundle
        .join("Contents")
        .join("PlugIns")
        .join(format!("{FINDER_EXTENSION_NAME}.appex"))
}

pub fn duplicate_app_bundle_cleanup_paths(
    source_app_bundle: &Path,
    target_app_bundle: &Path,
) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    push_cleanup_path(&mut paths, source_app_bundle, target_app_bundle);
    push_cleanup_path(
        &mut paths,
        &legacy_user_installed_app_path()?,
        target_app_bundle,
    );
    Ok(paths)
}

pub fn build_app_bundle(helper_executable: &Path, output_root: &Path) -> Result<AppBundleLayout> {
    if !helper_executable.is_file() {
        return Err(format!(
            "helper executable does not exist: {}",
            helper_executable.display()
        )
        .into());
    }

    let layout = bundle_layout(output_root);
    if layout.app_bundle.exists() {
        fs::remove_dir_all(&layout.app_bundle)?;
    }

    fs::create_dir_all(&layout.app_macos)?;
    fs::create_dir_all(&layout.finder_extension_macos)?;
    let source_root = output_root.join(".build-sources");
    fs::create_dir_all(&source_root)?;
    fs::write(&layout.app_info_plist, app_info_plist())?;
    fs::write(
        &layout.finder_extension_info_plist,
        finder_sync_info_plist(),
    )?;
    fs::write(
        &layout.finder_extension_entitlements,
        finder_sync_entitlements_plist(),
    )?;
    fs::copy(helper_executable, &layout.helper_executable)?;
    fs::set_permissions(
        &layout.helper_executable,
        fs::metadata(helper_executable)?.permissions(),
    )?;

    let app_source_path = source_root.join("MacRightClick.swift");
    let finder_source_path = source_root.join("FinderSync.swift");
    fs::write(&app_source_path, app_source())?;
    fs::write(&finder_source_path, finder_sync_source())?;

    compile_swift(
        &app_source_path,
        &layout.app_executable,
        &["-framework", "Cocoa"],
        None,
    )?;
    compile_swift(
        &finder_source_path,
        &layout.finder_extension_executable,
        &finder_sync_swiftc_args(),
        Some(FINDER_EXTENSION_NAME),
    )?;

    sign_bundle(
        &layout.finder_extension_bundle,
        Some(&layout.finder_extension_entitlements),
    )?;
    sign_bundle(&layout.app_bundle, None)?;
    Ok(layout)
}

pub fn install_app_bundle(app_bundle: &Path, install_path: Option<&Path>) -> Result<PathBuf> {
    if !app_bundle.is_dir() {
        return Err(format!("app bundle does not exist: {}", app_bundle.display()).into());
    }

    let target = install_path
        .map(Path::to_path_buf)
        .unwrap_or(default_installed_app_path()?);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    stop_app_bundle_processes(&target);
    if target.exists() {
        fs::remove_dir_all(&target)?;
    }
    copy_dir_all(app_bundle, &target)?;
    register_launch_services_app(&target)?;

    let extension = finder_extension_bundle_path(&target);
    register_finder_extension(&extension)?;
    enable_finder_extension()?;
    cleanup_duplicate_app_bundles(app_bundle, &target)?;
    restart_finder();
    Ok(target)
}

pub fn uninstall_app_bundle(install_path: Option<&Path>) -> Result<Option<PathBuf>> {
    unregister_finder_extension();
    let target = install_path
        .map(Path::to_path_buf)
        .unwrap_or(default_installed_app_path()?);
    if target.exists() {
        fs::remove_dir_all(&target)?;
        restart_finder();
        return Ok(Some(target));
    }
    if install_path.is_none() {
        let legacy = legacy_user_installed_app_path()?;
        if legacy.exists() {
            fs::remove_dir_all(&legacy)?;
            restart_finder();
            return Ok(Some(legacy));
        }
    }
    Ok(None)
}

pub fn register_finder_extension(extension_bundle: &Path) -> Result<()> {
    run_status(
        Command::new("/usr/bin/pluginkit")
            .arg("-a")
            .arg(extension_bundle),
        "register Finder extension",
    )
}

pub fn register_launch_services_app(app_bundle: &Path) -> Result<()> {
    run_status(
        Command::new(
            "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister",
        )
        .arg("-f")
        .arg(app_bundle),
        "register app with LaunchServices",
    )
}

pub fn enable_finder_extension() -> Result<()> {
    run_status(
        Command::new("/usr/bin/pluginkit")
            .arg("-e")
            .arg("use")
            .arg("-i")
            .arg(FINDER_EXTENSION_BUNDLE_ID),
        "enable Finder extension",
    )
}

pub fn pluginkit_matches() -> Result<String> {
    let output = Command::new("/usr/bin/pluginkit")
        .arg("-m")
        .arg("-i")
        .arg(FINDER_EXTENSION_BUNDLE_ID)
        .output()?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

fn unregister_finder_extension() {
    let _ = Command::new("/usr/bin/pluginkit")
        .arg("-e")
        .arg("ignore")
        .arg("-i")
        .arg(FINDER_EXTENSION_BUNDLE_ID)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn unregister_finder_extension_path(extension_bundle: &Path) {
    let _ = Command::new("/usr/bin/pluginkit")
        .arg("-r")
        .arg(extension_bundle)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn cleanup_duplicate_app_bundles(source_app_bundle: &Path, target_app_bundle: &Path) -> Result<()> {
    for path in duplicate_app_bundle_cleanup_paths(source_app_bundle, target_app_bundle)? {
        stop_app_bundle_processes(&path);
        unregister_finder_extension_path(&finder_extension_bundle_path(&path));
        if path.exists() {
            fs::remove_dir_all(path)?;
        }
    }
    Ok(())
}

fn push_cleanup_path(paths: &mut Vec<PathBuf>, candidate: &Path, target: &Path) {
    if candidate == target || paths.iter().any(|path| path == candidate) {
        return;
    }
    paths.push(candidate.to_path_buf());
}

fn stop_app_bundle_processes(app_bundle: &Path) {
    let app_executable = app_bundle
        .join("Contents")
        .join("MacOS")
        .join(APP_EXECUTABLE_NAME);
    let extension_executable = finder_extension_bundle_path(app_bundle)
        .join("Contents")
        .join("MacOS")
        .join(FINDER_EXTENSION_NAME);
    kill_process_matching_path(&app_executable);
    kill_process_matching_path(&extension_executable);
}

fn kill_process_matching_path(executable: &Path) {
    let _ = Command::new("/usr/bin/pkill")
        .arg("-f")
        .arg(executable.as_os_str())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn restart_finder() {
    let _ = Command::new("/usr/bin/killall")
        .arg("Finder")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn compile_swift(
    source: &Path,
    output: &Path,
    framework_args: &[&str],
    module_name: Option<&str>,
) -> Result<()> {
    let mut command = Command::new("swiftc");
    if let Some(module_name) = module_name {
        command.arg("-module-name").arg(module_name);
    }
    command.arg(source).arg("-o").arg(output);
    for arg in framework_args {
        command.arg(arg);
    }
    run_status(&mut command, "compile Swift source")
}

fn sign_bundle(bundle: &Path, entitlements: Option<&Path>) -> Result<()> {
    let identity = codesign_identity().unwrap_or_else(|| "-".to_string());
    let mut command = Command::new("/usr/bin/codesign");
    command.arg("--force");
    if let Some(entitlements) = entitlements {
        command.arg("--entitlements").arg(entitlements);
    }
    command.arg("--sign").arg(identity).arg(bundle);
    run_status(&mut command, "sign app bundle")
}

pub fn codesign_identity() -> Option<String> {
    if let Ok(identity) = std::env::var("MRC_CODESIGN_IDENTITY") {
        if !identity.trim().is_empty() {
            return Some(identity);
        }
    }

    let output = Command::new("/usr/bin/security")
        .arg("find-identity")
        .arg("-p")
        .arg("codesigning")
        .arg("-v")
        .output()
        .ok()?;
    parse_codesign_identity(&String::from_utf8_lossy(&output.stdout))
}

pub fn parse_codesign_identity(output: &str) -> Option<String> {
    output
        .lines()
        .filter(|line| line.contains("Apple Development:"))
        .find_map(|line| {
            let start = line.find('"')?;
            let end = line[start + 1..].find('"')? + start + 1;
            Some(line[start + 1..end].to_string())
        })
}

fn run_status(command: &mut Command, description: &str) -> Result<()> {
    let output = command.output()?;
    if output.status.success() {
        return Ok(());
    }

    Err(format!(
        "{description} failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
    .into())
}

fn copy_dir_all(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let destination = target.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&entry.path(), &destination)?;
        } else {
            fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}
