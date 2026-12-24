use mac_rightclick::services::{
    install_helper_binary, service_definitions, workflow_document, ServiceAction,
};
use std::fs;
use std::process::Command;

#[test]
fn service_definitions_cover_requested_context_menu_actions() {
    let services = service_definitions();
    let labels: Vec<_> = services.iter().map(|service| service.label()).collect();

    assert_eq!(
        labels,
        vec![
            "MRC - Open Terminal Here",
            "MRC - Open Claude Code Here",
            "MRC - Open Codex Here",
            "MRC - Open OpenCode Here",
            "MRC - Open VS Code Here",
            "MRC - New WPS Writer Document",
            "MRC - New WPS Spreadsheet",
            "MRC - New WPS Presentation",
            "MRC - New WPS PDF",
            "MRC - New Text File"
        ]
    );

    assert!(services
        .iter()
        .any(|service| service.action == ServiceAction::OpenTerminal));
    assert!(services.iter().all(|service| service.accepts_finder_items));
}

#[test]
fn generated_workflow_document_is_valid_plist_and_invokes_the_binary() {
    let service = service_definitions()
        .into_iter()
        .find(|service| service.action == ServiceAction::OpenCodex)
        .expect("codex service exists");
    let xml = workflow_document(&service, "/tmp/mac rightclick & tool").expect("workflow xml");

    assert!(xml.contains("Run Shell Script.action"));
    assert!(xml.contains("com.apple.Automator.fileSystemObject"));
    assert!(xml.contains("run open-codex"));
    assert!(xml.contains("/tmp/mac rightclick &amp; tool"));

    let path = std::env::temp_dir().join(format!(
        "mac-rightclick-workflow-{}.wflow",
        std::process::id()
    ));
    fs::write(&path, xml).expect("write workflow plist");

    let output = Command::new("plutil")
        .arg("-lint")
        .arg(&path)
        .output()
        .expect("run plutil");
    let _ = fs::remove_file(&path);

    assert!(
        output.status.success(),
        "plutil failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn install_helper_binary_copies_executable_to_stable_app_support_path() {
    let temp = std::env::temp_dir().join(format!("mac-rightclick-helper-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(&temp).expect("create temp dir");
    let source = temp.join("source-bin");
    fs::write(&source, b"fake executable").expect("write source");

    let app_support = temp.join("Application Support").join("mac-rightclick");
    let installed =
        install_helper_binary(&source, Some(&app_support)).expect("install helper binary");

    assert_eq!(installed, app_support.join("mac-rightclick"));
    assert_eq!(
        fs::read(installed).expect("read installed helper"),
        b"fake executable"
    );
}
