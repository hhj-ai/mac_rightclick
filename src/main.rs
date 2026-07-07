use mac_rightclick::actions;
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
                println!("{}\t{}", service.action.run_argument(), service.label);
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
  mac-rightclick uninstall
  mac-rightclick doctor
  mac-rightclick list-services
  mac-rightclick wps-types
  mac-rightclick run <action> [finder-path ...]

Actions:
  open-terminal
  open-claude
  open-codex
  open-opencode
  new-wps-writer
  new-wps-spreadsheet
  new-wps-presentation
  new-wps-pdf
  new-text-file
"#
    );
}

fn run_doctor() -> Result<()> {
    let executable = std::env::current_exe()?;
    println!("binary: {}", executable.display());
    println!("binary exists: {}", executable.exists());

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

    for tool in ["claude", "codex", "opencode"] {
        match find_in_path(tool) {
            Some(path) => println!("cli: {tool}\t{}", path.display()),
            None => println!("cli: {tool}\tmissing from PATH"),
        }
    }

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
