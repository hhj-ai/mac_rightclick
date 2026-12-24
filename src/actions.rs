use crate::error::Result;
use crate::services::ServiceAction;
use crate::templates::{create_template_file, WpsTemplateKind};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const VSCODE_BUNDLE_ID: &str = "com.microsoft.VSCode";

pub fn run_action<I, S>(action_name: &str, args: I) -> Result<()>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let action = ServiceAction::from_run_argument(action_name)
        .ok_or_else(|| format!("unknown action: {action_name}"))?;
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();

    match action {
        ServiceAction::OpenTerminal => {
            open_terminal_here(args)?;
        }
        ServiceAction::OpenClaude | ServiceAction::OpenCodex | ServiceAction::OpenOpenCode => {
            let tool = action
                .cli_tool()
                .ok_or_else(|| format!("no CLI configured for action: {action_name}"))?;
            open_cli_here(tool, args)?;
        }
        ServiceAction::OpenVsCode => {
            open_vscode_here(args)?;
        }
        ServiceAction::NewWpsWriter => {
            create_new_template(WpsTemplateKind::Docx, args)?;
        }
        ServiceAction::NewWpsSpreadsheet => {
            create_new_template(WpsTemplateKind::Xlsx, args)?;
        }
        ServiceAction::NewWpsPresentation => {
            create_new_template(WpsTemplateKind::Pptx, args)?;
        }
        ServiceAction::NewWpsPdf => {
            create_new_template(WpsTemplateKind::Pdf, args)?;
        }
        ServiceAction::NewTextFile => {
            create_new_template(WpsTemplateKind::Txt, args)?;
        }
    }

    Ok(())
}

pub fn target_directory_from_args<I, S>(args: I) -> Result<PathBuf>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    if let Some(first) = args.into_iter().next() {
        let path = PathBuf::from(first.into());
        return target_directory_from_path(&path);
    }

    finder_insertion_location()
}

pub fn target_directory_from_path(path: &Path) -> Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };

    if absolute.is_dir() {
        return Ok(absolute);
    }

    if absolute.is_file() {
        return absolute
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| format!("selected file has no parent: {}", absolute.display()).into());
    }

    if let Some(parent) = absolute.parent() {
        if parent.exists() {
            return Ok(parent.to_path_buf());
        }
    }

    Err(format!("selected path does not exist: {}", absolute.display()).into())
}

pub fn unique_child_path(dir: &Path, base_name: &str, extension: &str) -> PathBuf {
    let first = file_name(base_name, extension, None);
    let first_path = dir.join(first);
    if !first_path.exists() {
        return first_path;
    }

    for index in 2.. {
        let candidate = dir.join(file_name(base_name, extension, Some(index)));
        if !candidate.exists() {
            return candidate;
        }
    }

    unreachable!("unbounded search should always find a free file name")
}

pub fn open_terminal_here<I, S>(args: I) -> Result<PathBuf>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let dir = target_directory_from_args(args)?;
    run_terminal_command(&dir, "clear")?;
    Ok(dir)
}

/// Shell command typed into Terminal for a CLI launcher.
///
/// 不使用 `exec`：CLI 退出（例如 Ctrl-C）后要回到当前目录的 shell，而不是让窗口变成「进程已结束」。
pub fn cli_shell_command(tool: &str) -> String {
    tool.to_string()
}

pub fn open_cli_here<I, S>(tool: &str, args: I) -> Result<PathBuf>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let dir = target_directory_from_args(args)?;
    run_terminal_command(&dir, &cli_shell_command(tool))?;
    Ok(dir)
}

/// Opens the target folder in Visual Studio Code.
///
/// 通过 bundle id 启动，不依赖 PATH 里的 `code` 命令，也不需要经过 Terminal。
pub fn open_vscode_here<I, S>(args: I) -> Result<PathBuf>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let dir = target_directory_from_args(args)?;
    let output = Command::new("/usr/bin/open")
        .arg("-b")
        .arg(VSCODE_BUNDLE_ID)
        .arg(&dir)
        .output()?;

    if output.status.success() {
        return Ok(dir);
    }

    Err(format!(
        "could not open {} in Visual Studio Code (is it installed?): {}",
        dir.display(),
        String::from_utf8_lossy(&output.stderr).trim()
    )
    .into())
}

pub fn create_new_template<I, S>(kind: WpsTemplateKind, args: I) -> Result<PathBuf>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let dir = target_directory_from_args(args)?;
    fs::create_dir_all(&dir)?;

    let path = unique_child_path(&dir, kind.base_name(), kind.extension());
    create_template_file(&path, kind)?;

    // Finder 右键创建文件后立刻选中新文件，测试环境可关闭这个 UI 副作用。
    if std::env::var_os("MRC_NO_REVEAL").is_none() {
        let _ = Command::new("open")
            .arg("-R")
            .arg(&path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    Ok(path)
}

fn file_name(base_name: &str, extension: &str, index: Option<usize>) -> String {
    let suffix = index.map(|value| format!(" {value}")).unwrap_or_default();
    if extension.is_empty() {
        format!("{base_name}{suffix}")
    } else {
        format!("{base_name}{suffix}.{extension}")
    }
}

fn finder_insertion_location() -> Result<PathBuf> {
    let script = r#"tell application "Finder"
    if (count of Finder windows) is 0 then
        return POSIX path of (path to desktop folder)
    end if
    return POSIX path of (target of front Finder window as alias)
end tell"#;

    let output = Command::new("osascript").arg("-e").arg(script).output()?;
    if !output.status.success() {
        return Err(format!(
            "failed to read Finder location: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    let path = String::from_utf8(output.stdout)?.trim().to_string();
    if path.is_empty() {
        return Err("Finder returned an empty location".into());
    }

    Ok(PathBuf::from(path))
}

fn run_terminal_command(dir: &Path, command: &str) -> Result<()> {
    // Terminal 未运行时，启动会自带一个空窗口；复用它，避免再开第二个窗口。
    let script = r#"on run argv
    set targetDir to item 1 of argv
    set commandText to item 2 of argv
    set shellCommand to "cd " & quoted form of targetDir & "; " & commandText
    set wasRunning to application "Terminal" is running
    tell application "Terminal"
        activate
        if wasRunning then
            do script shellCommand
        else
            repeat 20 times
                if (count of windows) > 0 then exit repeat
                delay 0.1
            end repeat
            if (count of windows) > 0 then
                do script shellCommand in window 1
            else
                do script shellCommand
            end if
        end if
    end tell
end run"#;

    let status = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .arg(dir)
        .arg(command)
        .status()?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("Terminal command failed with status {status}").into())
    }
}
