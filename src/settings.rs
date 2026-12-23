use std::io;
use std::process::Command;

use crate::config::{Config, MIN_INTERVAL_SECS, DEFAULT_INTERVAL_SECS};

const TITLE: &str = "Pacman Notifier";

/// Opens a small dialog to edit the check interval.
///
/// Returns the new interval in seconds when the user confirms a valid value.
/// Uses `kdialog` on KDE, `zenity` elsewhere, and falls back to opening the
/// config file in the default editor when neither is available.
pub fn ask_interval(current: u64) -> Option<u64> {
    let prompt = "Intervalo entre verificações (segundos):";
    let current = current.to_string();

    let answer = match run("kdialog", &["--title", TITLE, "--inputbox", prompt, &current]) {
        Ok(answer) => answer,
        Err(_) => match run(
            "zenity",
            &["--entry", "--title", TITLE, "--text", prompt, "--entry-text", &current],
        ) {
            Ok(answer) => answer,
            Err(_) => {
                open_config();
                return None;
            }
        },
    };

    let answer = answer?; // None = user canceled
    match answer.trim().parse::<u64>() {
        Ok(secs) if secs >= MIN_INTERVAL_SECS => Some(secs),
        _ => {
            show_error(&format!(
                "Valor inválido. Use um número inteiro de segundos (mínimo {MIN_INTERVAL_SECS})."
            ));
            None
        }
    }
}

/// Shows the About dialog: name, version and repository link.
pub fn show_about() {
    let version = env!("CARGO_PKG_VERSION");
    let repository = env!("CARGO_PKG_REPOSITORY");
    let mut text = format!("Pacman Notifier {version}");
    if !repository.is_empty() {
        text.push_str(&format!("\n{repository}"));
    }
    if run("kdialog", &["--title", TITLE, "--msgbox", &text]).is_err() {
        let _ = run("zenity", &["--info", "--title", TITLE, "--text", &text]);
    }
}

/// Runs a dialog command. `Ok(None)` means the user canceled; `Err` means the
/// command itself could not be run (e.g. not installed).
fn run(cmd: &str, args: &[&str]) -> Result<Option<String>, io::Error> {
    let output = Command::new(cmd).args(args).output()?;
    if output.status.success() {
        Ok(Some(String::from_utf8_lossy(&output.stdout).trim().to_string()))
    } else {
        Ok(None)
    }
}

fn show_error(message: &str) {
    let _ = run("kdialog", &["--title", TITLE, "--error", message])
        .or_else(|_| run("zenity", &["--error", "--title", TITLE, "--text", message]));
}

fn open_config() {
    let Some(path) = Config::path() else { return };
    if !path.exists() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, format!("interval_secs = {DEFAULT_INTERVAL_SECS}\n"));
    }
    let _ = Command::new("xdg-open").arg(&path).spawn();
}
