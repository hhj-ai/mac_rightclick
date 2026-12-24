use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mac-rightclick")
}

fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "mac-rightclick-cli-{}-{}",
        name,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("create temp dir");
    path
}

#[test]
fn help_lists_user_facing_commands() {
    let output = Command::new(bin())
        .arg("--help")
        .output()
        .expect("run help");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("install"));
    assert!(stdout.contains("uninstall"));
    assert!(stdout.contains("doctor"));
    assert!(stdout.contains("wps-types"));
}

#[test]
fn list_services_prints_all_finder_actions() {
    let output = Command::new(bin())
        .arg("list-services")
        .output()
        .expect("run list-services");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("MRC - Open Terminal Here"));
    assert!(stdout.contains("MRC - Open Claude Code Here"));
    assert!(stdout.contains("open-vscode\tMRC - Open VS Code Here"));
    assert!(stdout.contains("MRC - New WPS Presentation"));
}

#[test]
fn wps_types_prints_supported_extensions_and_creatable_flags() {
    let output = Command::new(bin())
        .arg("wps-types")
        .output()
        .expect("run wps-types");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("docx"));
    assert!(stdout.contains("xlsx"));
    assert!(stdout.contains("pptx"));
    assert!(stdout.contains("creatable"));
}

#[test]
fn help_lists_app_bundle_commands() {
    let output = Command::new(bin())
        .arg("--help")
        .output()
        .expect("run help");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("build-app"));
    assert!(stdout.contains("install-app"));
    assert!(stdout.contains("uninstall-app"));
}

#[test]
fn doctor_reports_finder_extension_bundle_id() {
    let output = Command::new(bin())
        .arg("doctor")
        .output()
        .expect("run doctor");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("finder extension id: com.hhjai.macrightclick.findersync"));
    assert!(stdout.contains("legacy user app:"));
    assert!(stdout.contains("development app:"));
}

#[test]
fn run_new_text_file_creates_file_in_selected_directory() {
    let dir = temp_dir("new-text");
    let output = Command::new(bin())
        .env("MRC_NO_REVEAL", "1")
        .args(["run", "new-text-file"])
        .arg(&dir)
        .output()
        .expect("run new-text-file");

    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.join("Untitled Text.txt").exists());
}
