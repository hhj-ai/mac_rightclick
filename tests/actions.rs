use mac_rightclick::actions::{cli_shell_command, target_directory_from_args, unique_child_path};
use std::fs;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mac-rightclick-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("create temp dir");
    path
}

#[test]
fn target_directory_uses_folder_or_parent_of_selected_file() {
    let dir = temp_dir("target-dir");
    let file = dir.join("selected.txt");
    fs::write(&file, "selected").expect("write selected file");

    assert_eq!(
        target_directory_from_args([dir.as_os_str().to_owned()]).expect("folder target"),
        dir
    );
    assert_eq!(
        target_directory_from_args([file.as_os_str().to_owned()]).expect("file parent target"),
        file.parent().expect("parent").to_path_buf()
    );
}

#[test]
fn unique_child_path_never_overwrites_existing_files() {
    let dir = temp_dir("unique-path");
    fs::write(dir.join("Untitled.docx"), "one").expect("first existing file");
    fs::write(dir.join("Untitled 2.docx"), "two").expect("second existing file");

    assert_eq!(
        unique_child_path(&dir, "Untitled", "docx"),
        dir.join("Untitled 3.docx")
    );
}

#[test]
fn cli_command_keeps_the_shell_alive_after_the_cli_exits() {
    for tool in ["claude", "codex", "opencode"] {
        let command = cli_shell_command(tool);
        assert_eq!(command, tool);
        assert!(
            !command.contains("exec"),
            "exec would replace the shell and end the Terminal session with the CLI"
        );
    }
}
