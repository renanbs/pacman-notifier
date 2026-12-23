use std::process::Command;

const TITLE: &str = "Pacman Notifier";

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

fn run(cmd: &str, args: &[&str]) -> Result<(), std::io::Error> {
    Command::new(cmd).args(args).status().map(|_| ())
}
