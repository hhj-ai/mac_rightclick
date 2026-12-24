use mac_rightclick::actions;
use mac_rightclick::app_bundle;
use mac_rightclick::error::Result;
use mac_rightclick::services;
use mac_rightclick::wps;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = real_main() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<()> {
    let mut args = std::env::args_os();
    let _program = args.next();
    let command = args.next().unwrap_or_else(|| OsString::from("--help"));

    match command.to_string_lossy().as_ref() {
        "-h" | "--help" | "help" => {
            print_help();
        }
        "install" => {
            let executable = std::env::current_exe()?;
            let helper = services::install_helper_binary(&executable, None)?;
            let installed = services::install_services(&helper, None)?;
            println!("Helper binary: {}", helper.display());
            println!("Installed {} Finder services:", installed.len());
            for path in installed {
                println!("  {}", path.display());
            }
        }
        "build-app" => {
            let executable = std::env::current_exe()?;
            let layout =
                app_bundle::build_app_bundle(&executable, &app_bundle::default_dist_dir())?;
            println!("Built app: {}", layout.app_bundle.display());
            println!(
                "Finder extension: {}",
                layout.finder_extension_bundle.display()
            );
        }
        "install-app" => {
            let executable = std::env::current_exe()?;
            let layout =
                app_bundle::build_app_bundle(&executable, &app_bundle::default_dist_dir())?;
            let installed = app_bundle::install_app_bundle(&layout.app_bundle, None)?;
            let removed_services = services::uninstall_services(None)?;
            println!("Installed app: {}", installed.display());
            println!(
                "Finder extension id: {}",
                app_bundle::FINDER_EXTENSION_BUNDLE_ID
            );
            println!("Removed legacy services: {}", removed_services.len());
            println!("Open the app once, then enable MacRightClickFinderSync in System Settings if it is not visible in Finder yet.");
        }
        "uninstall-app" => {
            let removed = app_bundle::uninstall_app_bundle(None)?;
            match removed {
                Some(path) => println!("Removed app: {}", path.display()),
                None => println!("App was not installed"),
            }
        }
        "uninstall" => {
            let removed = services::uninstall_services(None)?;
            let helper = services::remove_helper_binary(None)?;
            println!("Removed {} Finder services:", removed.len());
            for path in removed {
                println!("  {}", path.display());
            }
            if let Some(path) = helper {
                println!("Removed helper binary: {}", path.display());
            }
        }
        "doctor" => {
            run_doctor()?;
        }
        "list-services" => {
            for service in services::service_definitions() {
                println!("{}\t{}", service.action.run_argument(), service.label());
            }
        }
        "wps-types" => {
            println!("extension\tfamily\tcreatable\tdescription");
            for file_type in wps::default_wps_file_types() {
                println!(
                    "{}\t{}\t{}\t{}",
                    file_type.extension,
                    file_type.family.as_str(),
                    if file_type.creatable {
                        "creatable"
                    } else {
                        "-"
                    },
                    file_type.description
                );
            }
        }
        "run" => {
            let action = args
                .next()
                .ok_or("missing action name after `run`; see `mac-rightclick --help`")?;
            let action = action.to_string_lossy().to_string();
            actions::run_action(&action, args)?;
        }
        other => {
            return Err(format!("unknown command: {other}").into());
        }
    }

    Ok(())
}

fn print_help() {
    println!(
        r#"mac-rightclick

Lightweight macOS Finder right-click enhancements backed by Rust.

Usage:
  mac-rightclick install
  mac-rightclick build-app
  mac-rightclick install-app
  mac-rightclick uninstall-app
  mac-rightclick uninstall
  mac-rightclick doctor
  mac-rightclick list-services
  mac-rightclick wps-types
  mac-rightclick run <action> [finder-path ...]

Actions:"#
    );
    for service in services::service_definitions() {
        println!("  {}", service.action.run_argument());
    }
}

fn run_doctor() -> Result<()> {
    let executable = std::env::current_exe()?;
    println!("binary: {}", executable.display());
    println!("binary exists: {}", executable.exists());
    println!("app name: {}", app_bundle::APP_NAME);
    println!("app bundle id: {}", app_bundle::APP_BUNDLE_ID);
    println!(
        "finder extension id: {}",
        app_bundle::FINDER_EXTENSION_BUNDLE_ID
    );

    let installed_app = app_bundle::default_installed_app_path()?;
    println!("installed app: {}", installed_app.display());
    println!("installed app exists: {}", installed_app.exists());
    let legacy_app = app_bundle::legacy_user_installed_app_path()?;
    println!("legacy user app: {}", legacy_app.display());
    println!("legacy user app exists: {}", legacy_app.exists());
    let development_app = app_bundle::bundle_layout(&app_bundle::default_dist_dir()).app_bundle;
    println!("development app: {}", development_app.display());
    println!("development app exists: {}", development_app.exists());

    let pluginkit = app_bundle::pluginkit_matches()?;
    if pluginkit.trim().is_empty() {
        println!("pluginkit: finder extension not registered");
    } else {
        println!("pluginkit: {}", pluginkit.trim());
    }

    let services_dir = services::default_services_dir()?;
    println!("services dir: {}", services_dir.display());
    println!("services dir exists: {}", services_dir.exists());

    for path in services::installed_service_paths(Some(&services_dir))? {
        println!(
            "service: {}\t{}",
            path.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("<invalid>"),
            if path.exists() {
                "installed"
            } else {
                "missing"
            }
        );
    }

    let cli_tools = services::service_definitions()
        .into_iter()
        .filter_map(|service| service.action.cli_tool());
    for tool in cli_tools {
        match find_in_path(tool) {
            Some(path) => println!("cli: {tool}\t{}", path.display()),
            None => println!("cli: {tool}\tmissing from PATH"),
        }
    }

    let vscode_path = Path::new("/Applications/Visual Studio Code.app");
    println!(
        "vscode: {}\t{}",
        vscode_path.display(),
        if vscode_path.exists() {
            "installed"
        } else {
            "missing"
        }
    );

    let wps_path = Path::new("/Applications/wpsoffice.app");
    println!(
        "wps: {}\t{}",
        wps_path.display(),
        if wps_path.exists() {
            "installed"
        } else {
            "missing"
        }
    );

    Ok(())
}

fn find_in_path(command: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(command);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}
