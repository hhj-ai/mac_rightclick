use crate::error::Result;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAction {
    OpenTerminal,
    OpenClaude,
    OpenCodex,
    OpenOpenCode,
    NewWpsWriter,
    NewWpsSpreadsheet,
    NewWpsPresentation,
    NewWpsPdf,
    NewTextFile,
}

impl ServiceAction {
    pub fn run_argument(self) -> &'static str {
        match self {
            ServiceAction::OpenTerminal => "open-terminal",
            ServiceAction::OpenClaude => "open-claude",
            ServiceAction::OpenCodex => "open-codex",
            ServiceAction::OpenOpenCode => "open-opencode",
            ServiceAction::NewWpsWriter => "new-wps-writer",
            ServiceAction::NewWpsSpreadsheet => "new-wps-spreadsheet",
            ServiceAction::NewWpsPresentation => "new-wps-presentation",
            ServiceAction::NewWpsPdf => "new-wps-pdf",
            ServiceAction::NewTextFile => "new-text-file",
        }
    }

    pub fn from_run_argument(value: &str) -> Option<Self> {
        service_definitions()
            .into_iter()
            .find(|service| service.action.run_argument() == value)
            .map(|service| service.action)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceDefinition {
    pub label: &'static str,
    pub workflow_name: &'static str,
    pub action: ServiceAction,
    pub accepts_finder_items: bool,
}

pub fn service_definitions() -> Vec<ServiceDefinition> {
    vec![
        ServiceDefinition {
            label: "MRC - Open Terminal Here",
            workflow_name: "MRC - Open Terminal Here.workflow",
            action: ServiceAction::OpenTerminal,
            accepts_finder_items: true,
        },
        ServiceDefinition {
            label: "MRC - Open Claude Code Here",
            workflow_name: "MRC - Open Claude Code Here.workflow",
            action: ServiceAction::OpenClaude,
            accepts_finder_items: true,
        },
        ServiceDefinition {
            label: "MRC - Open Codex Here",
            workflow_name: "MRC - Open Codex Here.workflow",
            action: ServiceAction::OpenCodex,
            accepts_finder_items: true,
        },
        ServiceDefinition {
            label: "MRC - Open OpenCode Here",
            workflow_name: "MRC - Open OpenCode Here.workflow",
            action: ServiceAction::OpenOpenCode,
            accepts_finder_items: true,
        },
        ServiceDefinition {
            label: "MRC - New WPS Writer Document",
            workflow_name: "MRC - New WPS Writer Document.workflow",
            action: ServiceAction::NewWpsWriter,
            accepts_finder_items: true,
        },
        ServiceDefinition {
            label: "MRC - New WPS Spreadsheet",
            workflow_name: "MRC - New WPS Spreadsheet.workflow",
            action: ServiceAction::NewWpsSpreadsheet,
            accepts_finder_items: true,
        },
        ServiceDefinition {
            label: "MRC - New WPS Presentation",
            workflow_name: "MRC - New WPS Presentation.workflow",
            action: ServiceAction::NewWpsPresentation,
            accepts_finder_items: true,
        },
        ServiceDefinition {
            label: "MRC - New WPS PDF",
            workflow_name: "MRC - New WPS PDF.workflow",
            action: ServiceAction::NewWpsPdf,
            accepts_finder_items: true,
        },
        ServiceDefinition {
            label: "MRC - New Text File",
            workflow_name: "MRC - New Text File.workflow",
            action: ServiceAction::NewTextFile,
            accepts_finder_items: true,
        },
    ]
}

pub fn default_services_dir() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(PathBuf::from(home).join("Library").join("Services"))
}

pub fn default_app_support_dir() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(PathBuf::from(home)
        .join("Library")
        .join("Application Support")
        .join("mac-rightclick"))
}

pub fn install_helper_binary(
    executable_path: &Path,
    app_support_dir: Option<&Path>,
) -> Result<PathBuf> {
    let dir = app_support_dir
        .map(Path::to_path_buf)
        .unwrap_or(default_app_support_dir()?);
    fs::create_dir_all(&dir)?;

    let target = dir.join("mac-rightclick");
    if executable_path != target {
        fs::copy(executable_path, &target)?;
        let permissions = fs::metadata(executable_path)?.permissions();
        fs::set_permissions(&target, permissions)?;
    }
    Ok(target)
}

pub fn remove_helper_binary(app_support_dir: Option<&Path>) -> Result<Option<PathBuf>> {
    let dir = app_support_dir
        .map(Path::to_path_buf)
        .unwrap_or(default_app_support_dir()?);
    let target = dir.join("mac-rightclick");
    if target.exists() {
        fs::remove_file(&target)?;
        return Ok(Some(target));
    }
    Ok(None)
}

pub fn install_services(
    executable_path: &Path,
    services_dir: Option<&Path>,
) -> Result<Vec<PathBuf>> {
    let dir = services_dir
        .map(Path::to_path_buf)
        .unwrap_or(default_services_dir()?);
    fs::create_dir_all(&dir)?;

    let mut installed = Vec::new();
    for service in service_definitions() {
        let workflow_dir = dir.join(service.workflow_name);
        let contents_dir = workflow_dir.join("Contents");
        if workflow_dir.exists() {
            fs::remove_dir_all(&workflow_dir)?;
        }
        fs::create_dir_all(&contents_dir)?;
        fs::write(
            contents_dir.join("document.wflow"),
            workflow_document(&service, &executable_path.to_string_lossy())?,
        )?;
        fs::write(
            contents_dir.join("Info.plist"),
            workflow_info_plist(&service),
        )?;
        installed.push(workflow_dir);
    }

    refresh_services_menu();
    Ok(installed)
}

pub fn uninstall_services(services_dir: Option<&Path>) -> Result<Vec<PathBuf>> {
    let dir = services_dir
        .map(Path::to_path_buf)
        .unwrap_or(default_services_dir()?);

    let mut removed = Vec::new();
    for service in service_definitions() {
        let workflow_dir = dir.join(service.workflow_name);
        if workflow_dir.exists() {
            fs::remove_dir_all(&workflow_dir)?;
            removed.push(workflow_dir);
        }
    }

    refresh_services_menu();
    Ok(removed)
}

pub fn installed_service_paths(services_dir: Option<&Path>) -> Result<Vec<PathBuf>> {
    let dir = services_dir
        .map(Path::to_path_buf)
        .unwrap_or(default_services_dir()?);
    Ok(service_definitions()
        .into_iter()
        .map(|service| dir.join(service.workflow_name))
        .collect())
}

pub fn workflow_document(service: &ServiceDefinition, executable_path: &str) -> Result<String> {
    let script = format!(
        "set -e\n{} run {} \"$@\"\n",
        shell_quote(executable_path),
        service.action.run_argument()
    );

    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>AMApplicationBuild</key>
    <string>521</string>
    <key>AMApplicationVersion</key>
    <string>2.10</string>
    <key>actions</key>
    <array>
        <dict>
            <key>action</key>
            <dict>
                <key>AMAccepts</key>
                <dict>
                    <key>Container</key>
                    <string>List</string>
                    <key>Optional</key>
                    <true/>
                    <key>Types</key>
                    <array>
                        <string>com.apple.cocoa.path</string>
                    </array>
                </dict>
                <key>AMActionVersion</key>
                <string>2.0.3</string>
                <key>AMProvides</key>
                <dict>
                    <key>Container</key>
                    <string>List</string>
                    <key>Types</key>
                    <array>
                        <string>com.apple.cocoa.path</string>
                    </array>
                </dict>
                <key>ActionBundlePath</key>
                <string>/System/Library/Automator/Run Shell Script.action</string>
                <key>ActionName</key>
                <string>Run Shell Script</string>
                <key>ActionParameters</key>
                <dict>
                    <key>COMMAND_STRING</key>
                    <string>{script}</string>
                    <key>CheckedForUserDefaultShell</key>
                    <true/>
                    <key>inputMethod</key>
                    <integer>1</integer>
                    <key>shell</key>
                    <string>/bin/zsh</string>
                </dict>
                <key>BundleIdentifier</key>
                <string>com.apple.RunShellScript</string>
                <key>CFBundleVersion</key>
                <string>2.0.3</string>
            </dict>
            <key>isViewVisible</key>
            <false/>
        </dict>
    </array>
    <key>connectors</key>
    <dict/>
    <key>workflowMetaData</key>
    <dict>
        <key>applicationBundleIDsByPath</key>
        <dict>
            <key>/System/Library/CoreServices/Finder.app</key>
            <string>com.apple.finder</string>
        </dict>
        <key>applicationPaths</key>
        <array>
            <string>/System/Library/CoreServices/Finder.app</string>
        </array>
        <key>inputTypeIdentifier</key>
        <string>com.apple.Automator.fileSystemObject</string>
        <key>outputTypeIdentifier</key>
        <string>com.apple.Automator.nothing</string>
        <key>presentationMode</key>
        <integer>15</integer>
        <key>processesInput</key>
        <integer>1</integer>
        <key>serviceInputTypeIdentifier</key>
        <string>com.apple.Automator.fileSystemObject</string>
        <key>serviceOutputTypeIdentifier</key>
        <string>com.apple.Automator.nothing</string>
        <key>serviceProcessesInput</key>
        <integer>1</integer>
        <key>serviceProcessesInputTypeIdentifier</key>
        <string>com.apple.Automator.fileSystemObject</string>
    </dict>
</dict>
</plist>
"#,
        script = escape_xml(&script)
    ))
}

fn workflow_info_plist(service: &ServiceDefinition) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>{label}</string>
    <key>CFBundlePackageType</key>
    <string>WFLW</string>
    <key>CFBundleVersion</key>
    <string>1</string>
</dict>
</plist>
"#,
        label = escape_xml(service.label)
    )
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn refresh_services_menu() {
    let _ = Command::new("/System/Library/CoreServices/pbs")
        .arg("-flush")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
