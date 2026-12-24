use mac_rightclick::app_bundle::{
    app_info_plist, bundle_layout, default_installed_app_path, duplicate_app_bundle_cleanup_paths,
    finder_extension_bundle_path, finder_sync_entitlements_plist, finder_sync_info_plist,
    finder_sync_source, finder_sync_swiftc_args, legacy_user_installed_app_path,
    parse_codesign_identity, APP_BUNDLE_ID, APP_NAME, BUNDLE_VERSION, FINDER_EXTENSION_BUNDLE_ID,
    FINDER_EXTENSION_NAME,
};
use mac_rightclick::services::service_definitions;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "mac-rightclick-app-{}-{}",
        name,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("create temp dir");
    path
}

fn assert_valid_plist(xml: &str, name: &str) {
    let path = temp_dir(&format!("plist-{name}")).join(name);
    fs::write(&path, xml).expect("write plist");
    let output = Command::new("plutil")
        .arg("-lint")
        .arg(&path)
        .output()
        .expect("run plutil");
    assert!(
        output.status.success(),
        "plutil failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn app_and_finder_extension_plists_are_valid_and_identifiable() {
    let app_plist = app_info_plist();
    assert!(app_plist.contains(APP_BUNDLE_ID));
    assert!(app_plist.contains(APP_NAME));
    assert!(app_plist.contains("<string>APPL</string>"));
    assert!(app_plist.contains("CFBundleURLSchemes"));
    assert!(app_plist.contains("<string>macrightclick</string>"));
    assert!(app_plist.contains("NSAppleEventsUsageDescription"));
    assert!(app_plist.contains(&format!("<string>{BUNDLE_VERSION}</string>")));
    assert_valid_plist(&app_plist, "AppInfo.plist");

    let extension_plist = finder_sync_info_plist();
    assert!(extension_plist.contains(FINDER_EXTENSION_BUNDLE_ID));
    assert!(extension_plist.contains(FINDER_EXTENSION_NAME));
    assert!(extension_plist.contains("<string>XPC!</string>"));
    assert!(extension_plist.contains("<string>com.apple.FinderSync</string>"));
    assert!(extension_plist.contains("<string>FinderSync</string>"));
    assert!(extension_plist.contains(&format!("<string>{BUNDLE_VERSION}</string>")));
    assert_valid_plist(&extension_plist, "ExtensionInfo.plist");
}

#[test]
fn finder_sync_entitlements_enable_app_sandbox() {
    let entitlements = finder_sync_entitlements_plist();
    assert!(entitlements.contains("com.apple.security.app-sandbox"));
    assert!(entitlements.contains("com.apple.security.files.user-selected.read-write"));
    assert_valid_plist(&entitlements, "FinderSync.entitlements");
}

#[test]
fn bundle_layout_places_rust_helper_and_appex_in_standard_locations() {
    let root = temp_dir("layout");
    let layout = bundle_layout(&root);

    assert_eq!(layout.app_bundle, root.join("MacRightClick.app"));
    assert_eq!(
        layout.app_executable,
        root.join("MacRightClick.app/Contents/MacOS/MacRightClick")
    );
    assert_eq!(
        layout.helper_executable,
        root.join("MacRightClick.app/Contents/MacOS/mac-rightclick")
    );
    assert_eq!(
        layout.finder_extension_bundle,
        root.join("MacRightClick.app/Contents/PlugIns/MacRightClickFinderSync.appex")
    );
    assert_eq!(
        layout.finder_extension_executable,
        root.join("MacRightClick.app/Contents/PlugIns/MacRightClickFinderSync.appex/Contents/MacOS/MacRightClickFinderSync")
    );
}

#[test]
fn finder_extension_path_is_derived_from_app_bundle() {
    assert_eq!(
        finder_extension_bundle_path(&PathBuf::from("/Applications/MacRightClick.app")),
        PathBuf::from(
            "/Applications/MacRightClick.app/Contents/PlugIns/MacRightClickFinderSync.appex"
        )
    );
}

#[test]
fn default_install_path_uses_system_applications_for_pluginkit_discovery() {
    assert_eq!(
        default_installed_app_path().expect("default app path"),
        PathBuf::from("/Applications/MacRightClick.app")
    );
}

#[test]
fn duplicate_cleanup_paths_include_development_and_legacy_apps() {
    let source = temp_dir("source").join("dist/MacRightClick.app");
    let target = default_installed_app_path().expect("default app path");
    let cleanup_paths =
        duplicate_app_bundle_cleanup_paths(&source, &target).expect("duplicate cleanup paths");

    assert!(cleanup_paths.contains(&source));
    assert!(
        cleanup_paths.contains(&legacy_user_installed_app_path().expect("legacy user app path"))
    );
    assert!(!cleanup_paths.contains(&target));
}

#[test]
fn finder_sync_source_exposes_all_requested_context_actions() {
    let source = finder_sync_source();

    let definitions = service_definitions();
    assert!(!definitions.is_empty());
    for definition in &definitions {
        let action = definition.action.run_argument();
        assert!(
            source.contains(&format!("runActionViaApp(\"{action}\")")),
            "missing action {action}"
        );
        assert!(
            source.contains(&format!("title: \"{}\"", definition.menu_title)),
            "missing menu title {}",
            definition.menu_title
        );
    }
    assert!(!source.contains("{{"), "unresolved template placeholder");
    assert_eq!(
        source.matches("NSMenuItem.separator()").count(),
        1,
        "open and new-file groups are separated once"
    );

    assert!(source.contains("FIFinderSyncController.default().directoryURLs"));
    assert!(source.contains("getpwuid(getuid())"));
    assert!(source.contains("realUserHomeDirectory()"));
    assert!(source.contains("MacRightClick monitoring"));
    assert!(source.contains("menu(for menuKind: FIMenuKind)"));
    assert!(source.contains("MacRightClick menu requested"));
    assert!(source.contains("runActionViaApp"));
    assert!(source.contains("NSWorkspace.shared.open"));
    assert!(source.contains("macrightclick"));
    assert!(!source.contains("Process()"));
    assert!(source.contains("selectedItemURLs()"));
    assert!(source.contains("targetedURL()"));
    assert!(source.contains("return [realUserHomeDirectory().path]"));
}

#[test]
fn app_source_handles_action_urls_outside_finder_sync_sandbox() {
    let source = mac_rightclick::app_bundle::app_source();

    assert!(source.contains("kInternetEventClass"));
    assert!(source.contains("handleGetURLEvent"));
    assert!(source.contains("macrightclick"));
    assert!(source.contains("runHelper(arguments"));
    assert!(source.contains("MacRightClick helper exited"));
}

#[test]
fn parses_first_apple_development_codesign_identity() {
    let output = r#"  1) ABCDEF0123456789 "Apple Development: user@example.com (TEAMID)"
  2) 0123456789ABCDEF "Developer ID Application: Example (TEAMID)"
     2 valid identities found
"#;

    assert_eq!(
        parse_codesign_identity(output),
        Some("Apple Development: user@example.com (TEAMID)".to_string())
    );
}

#[test]
fn finder_sync_compile_args_use_nsextension_main_entrypoint() {
    let args = finder_sync_swiftc_args();
    assert!(args.contains(&"-parse-as-library"));
    assert!(args.contains(&"_NSExtensionMain"));
    assert!(args.contains(&"FinderSync"));
}
