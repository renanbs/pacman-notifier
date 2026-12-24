use std::process::{Command, Stdio};

use crate::distro::{DistroInfo, DistroKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateAction {
    Auto,
    GarudaUpdate,
    Pamac,
    PacmanTerminal,
    AurHelper,
    RepoThenAur,
}

impl UpdateAction {
    pub const ALL: [UpdateAction; 5] = [
        UpdateAction::Auto,
        UpdateAction::GarudaUpdate,
        UpdateAction::Pamac,
        UpdateAction::PacmanTerminal,
        UpdateAction::AurHelper,
    ];

    pub fn from_config(value: &str) -> Self {
        match value.trim() {
            "garuda-toolbox" => UpdateAction::Auto,
            "garuda-update" => UpdateAction::GarudaUpdate,
            "pamac" => UpdateAction::Pamac,
            "pacman-terminal" => UpdateAction::PacmanTerminal,
            "aur-helper" => UpdateAction::AurHelper,
            _ => UpdateAction::Auto,
        }
    }

    pub fn config_value(self) -> &'static str {
        match self {
            UpdateAction::Auto => "auto",
            UpdateAction::GarudaUpdate => "garuda-update",
            UpdateAction::Pamac => "pamac",
            UpdateAction::PacmanTerminal => "pacman-terminal",
            UpdateAction::AurHelper => "aur-helper",
            UpdateAction::RepoThenAur => "auto",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            UpdateAction::Auto => "Auto (detect distro)",
            UpdateAction::GarudaUpdate => "Garuda Update (terminal)",
            UpdateAction::Pamac => "Pamac (Manjaro)",
            UpdateAction::PacmanTerminal => "Terminal: pacman -Syu",
            UpdateAction::AurHelper => "Terminal: paru/yay -Syu",
            UpdateAction::RepoThenAur => "Terminal: distro update, then paru/yay -Sua",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            UpdateAction::Auto => "Pick the best option for the detected distro",
            UpdateAction::GarudaUpdate => "Run garuda-update in a terminal",
            UpdateAction::Pamac => "Open Pamac update manager",
            UpdateAction::PacmanTerminal => "Run pacman -Syu in a terminal (run0, pkexec or sudo)",
            UpdateAction::AurHelper => "Run paru -Syu or yay -Syu in a terminal (repo + AUR)",
            UpdateAction::RepoThenAur => "Update distro packages, then AUR packages in one terminal",
        }
    }

    pub fn resolve(self, distro: &DistroInfo, aur: bool) -> ResolvedAction {
        let effective = match self {
            UpdateAction::Auto => match distro.kind() {
                DistroKind::Garuda if aur => UpdateAction::RepoThenAur,
                DistroKind::Manjaro if aur => UpdateAction::RepoThenAur,
                DistroKind::Arch if aur => UpdateAction::RepoThenAur,
                DistroKind::Garuda => UpdateAction::GarudaUpdate,
                DistroKind::Manjaro => UpdateAction::Pamac,
                DistroKind::Arch | DistroKind::Other => {
                    if aur {
                        UpdateAction::AurHelper
                    } else {
                        UpdateAction::PacmanTerminal
                    }
                }
            },
            other => other,
        };
        ResolvedAction { configured: self, effective }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedAction {
    pub configured: UpdateAction,
    pub effective: UpdateAction,
}

impl ResolvedAction {
    pub fn label(self) -> &'static str {
        self.effective.label()
    }
}

pub fn open_garuda_toolbox() -> Result<(), String> {
    spawn_gui("garuda-toolbox", &[])
}

pub fn run_action(action: UpdateAction, distro: &DistroInfo, aur: bool) -> Result<(), String> {
    let resolved = action.resolve(distro, aur);
    match resolved.effective {
        UpdateAction::Auto => unreachable!("auto resolves to a concrete action"),
        UpdateAction::GarudaUpdate => spawn_terminal_command(&privileged("garuda-update")),
        UpdateAction::Pamac => spawn_gui("pamac-manager", &["--updates"]),
        UpdateAction::PacmanTerminal => spawn_terminal_command(&privileged("pacman -Syu")),
        UpdateAction::AurHelper => {
            let helper = aur_helper(command_exists).ok_or("no AUR helper found (paru or yay)")?;
            spawn_terminal_command(&format!("{helper} -Syu"))
        }
        UpdateAction::RepoThenAur => {
            let helper = aur_helper(command_exists).ok_or("no AUR helper found (paru or yay)")?;
            let base = repo_update_command(distro, privileged);
            spawn_terminal_command(&sequence_command(&base, helper))
        }
    }
}

fn aur_helper(available: impl Fn(&str) -> bool) -> Option<&'static str> {
    ["paru", "yay"].into_iter().find(|&tool| available(tool))
}
fn sequence_command(base: &str, helper: &str) -> String {
    format!("{base} && {helper} -Sua")
}

fn repo_update_command(
    distro: &DistroInfo,
    elevate: impl Fn(&str) -> String,
) -> String {
    match distro.kind() {
        DistroKind::Garuda => elevate("garuda-update"),
        DistroKind::Manjaro => "pamac upgrade".to_string(),
        DistroKind::Arch => elevate("pacman -Syu"),
        DistroKind::Other => unreachable!("Other does not resolve to RepoThenAur"),
    }
}


/// Tools that can elevate the update command, most appropriate first.
///
/// `run0` is systemd's sudo replacement (no setuid, so it also works where
/// sudo is blocked by `no_new_privs`), `pkexec` is the polkit standard that
/// works on any desktop with a polkit agent, and `sudo` is the last resort.
const ESCALATION_TOOLS: [&str; 3] = ["run0", "pkexec", "sudo"];

fn escalation_tool(available: impl Fn(&str) -> bool) -> Option<&'static str> {
    ESCALATION_TOOLS.into_iter().find(|tool| available(tool))
}

/// Prefix `command` with the first available privilege escalation tool.
fn privileged(command: &str) -> String {
    match escalation_tool(command_exists) {
        Some(tool) => format!("{tool} {command}"),
        None => command.to_string(),
    }
}

fn spawn_gui(program: &str, args: &[&str]) -> Result<(), String> {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("failed to launch {program}: {e}"))
}

fn spawn_terminal_command(command: &str) -> Result<(), String> {
    let script = format!(
        "{command}; status=$?; echo; if [ $status -eq 0 ]; then echo 'Done. Press Enter to close...'; else echo 'Finished with errors. Press Enter to close...'; fi; read -r"
    );
    let terminals = terminal_candidates(&script);
    let mut tried: Vec<String> = Vec::new();
    for (program, args) in terminals {
        if !command_exists(&program) {
            continue;
        }
        tried.push(program.clone());
        match Command::new(&program)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(_) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("failed to launch {program}: {e}")),
        }
    }
    if tried.is_empty() {
        Err("no supported terminal emulator found (tried xdg-terminal-exec, $TERMINAL, konsole, gnome-terminal, xfce4-terminal, kitty, alacritty, foot, xterm)".to_string())
    } else {
        Err(format!("failed to launch terminal (tried: {})", tried.join(", ")))
    }
}

fn terminal_candidates(script: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();

    // XDG standard (preferred when present)
    out.push(("xdg-terminal-exec".into(), vec!["bash".into(), "-lc".into(), script.into()]));

    // User's preferred terminal
    if let Some(term) = std::env::var_os("TERMINAL") {
        let term = term.to_string_lossy().trim().to_string();
        if !term.is_empty() && !out.iter().any(|(p, _)| p == &term) {
            out.push((term, vec!["-e".into(), "bash".into(), "-lc".into(), script.into()]));
        }
    }

    let bash = |args: &[&str]| -> Vec<String> {
        let mut v: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        v.push("bash".into());
        v.push("-lc".into());
        v.push(script.into());
        v
    };

    out.push(("konsole".into(), bash(&["-e"])));
    out.push(("gnome-terminal".into(), bash(&["--"])));
    out.push(("kgx".into(), bash(&["--"])));
    out.push(("xfce4-terminal".into(), bash(&["-x"])));
    out.push(("mate-terminal".into(), bash(&["-x"])));
    out.push(("kitty".into(), bash(&[])));
    out.push(("alacritty".into(), bash(&["-e"])));
    out.push(("foot".into(), bash(&[])));
    out.push(("wezterm".into(), vec![
        "start".to_string(),
        "--".to_string(),
        "bash".to_string(),
        "-lc".to_string(),
        script.to_string(),
    ]));
    out.push(("xterm".into(), bash(&["-e"])));

    out
}

fn command_exists(program: &str) -> bool {
    // Absolute/relative path: check directly.
    if program.contains('/') {
        return std::path::Path::new(program).is_file();
    }
    let Some(path_os) = std::env::var_os("PATH") else { return false };
    std::env::split_paths(&path_os).any(|dir| dir.join(program).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distro::parse_os_release;

    fn garuda() -> DistroInfo {
        parse_os_release("ID=garuda\nID_LIKE=arch\nPRETTY_NAME=\"Garuda Linux\"\n")
    }

    fn manjaro() -> DistroInfo {
        parse_os_release("ID=manjaro\nID_LIKE=arch\nPRETTY_NAME=\"Manjaro Linux\"\n")
    }

    fn arch() -> DistroInfo {
        parse_os_release("ID=arch\nPRETTY_NAME=\"Arch Linux\"\n")
    }

    #[test]
    fn parses_action_config() {
        assert_eq!(UpdateAction::from_config("auto"), UpdateAction::Auto);
        assert_eq!(UpdateAction::from_config("garuda-toolbox"), UpdateAction::Auto);
        assert_eq!(UpdateAction::from_config("garuda-update"), UpdateAction::GarudaUpdate);
        assert_eq!(UpdateAction::from_config("pamac"), UpdateAction::Pamac);
        assert_eq!(UpdateAction::from_config("pacman-terminal"), UpdateAction::PacmanTerminal);
        assert_eq!(UpdateAction::from_config("aur-helper"), UpdateAction::AurHelper);
        assert_eq!(UpdateAction::from_config("unknown"), UpdateAction::Auto);
        assert_eq!(UpdateAction::from_config(""), UpdateAction::Auto);
    }

    #[test]
    fn round_trips_config_value() {
        for action in UpdateAction::ALL {
            assert_eq!(UpdateAction::from_config(action.config_value()), action);
        }
    }

    #[test]
    fn auto_resolves_by_distro() {
        assert_eq!(UpdateAction::Auto.resolve(&garuda(), false).effective, UpdateAction::GarudaUpdate);
        assert_eq!(UpdateAction::Auto.resolve(&manjaro(), false).effective, UpdateAction::Pamac);
        assert_eq!(UpdateAction::Auto.resolve(&arch(), false).effective, UpdateAction::PacmanTerminal);
    }

    #[test]
    fn auto_sequences_distro_then_aur_for_garuda_arch_and_manjaro() {
        assert_eq!(UpdateAction::Auto.resolve(&garuda(), true).effective, UpdateAction::RepoThenAur);
        assert_eq!(UpdateAction::Auto.resolve(&manjaro(), true).effective, UpdateAction::RepoThenAur);
        assert_eq!(UpdateAction::Auto.resolve(&arch(), true).effective, UpdateAction::RepoThenAur);
        let endeavouros = parse_os_release("ID=endeavouros\nID_LIKE=arch\n");
        assert_eq!(UpdateAction::Auto.resolve(&endeavouros, true).effective, UpdateAction::AurHelper);
    }

    #[test]
    fn explicit_pamac_stays_gui_action_when_aur_is_enabled() {
        assert_eq!(UpdateAction::Pamac.resolve(&manjaro(), true).effective, UpdateAction::Pamac);
    }

    #[test]
    fn auto_keeps_distro_tool_when_aur_enabled_on_garuda_or_manjaro() {
        assert_eq!(UpdateAction::Auto.resolve(&garuda(), false).effective, UpdateAction::GarudaUpdate);
        assert_eq!(UpdateAction::Auto.resolve(&manjaro(), false).effective, UpdateAction::Pamac);
        assert_eq!(UpdateAction::Auto.resolve(&arch(), false).effective, UpdateAction::PacmanTerminal);
    }
    #[test]
    fn repo_then_aur_sequence_short_circuits_and_is_aur_only() {
        assert_eq!(sequence_command("base", "paru"), "base && paru -Sua");
        assert_eq!(sequence_command("base", "yay"), "base && yay -Sua");

        let status = Command::new("bash")
            .args(["-lc", &sequence_command("false", "true")])
            .status()
            .expect("bash should execute the update sequence");
        assert!(!status.success(), "the helper must be skipped after a failed base command");
    }

    #[test]
    fn repo_update_command_keeps_pamac_unprivileged_and_escalates_garuda_and_arch() {
        let elevate = |command: &str| format!("elevated {command}");

        assert_eq!(repo_update_command(&manjaro(), elevate), "pamac upgrade");
        assert_eq!(repo_update_command(&garuda(), elevate), "elevated garuda-update");
        assert_eq!(repo_update_command(&arch(), elevate), "elevated pacman -Syu");
    }



    #[test]
    fn explicit_action_wins_over_distro() {
        assert_eq!(UpdateAction::Pamac.resolve(&manjaro(), true).effective, UpdateAction::Pamac);
        assert_eq!(UpdateAction::Pamac.resolve(&garuda(), false).effective, UpdateAction::Pamac);
        assert_eq!(UpdateAction::PacmanTerminal.resolve(&arch(), true).effective, UpdateAction::PacmanTerminal);
        assert_eq!(UpdateAction::AurHelper.resolve(&garuda(), false).effective, UpdateAction::AurHelper);
    }

    #[test]
    fn aur_helper_prefers_paru_then_yay() {
        assert_eq!(aur_helper(|_| true), Some("paru"));
        assert_eq!(aur_helper(|tool| tool == "yay"), Some("yay"));
        assert_eq!(aur_helper(|_| false), None);
    }

    #[test]
    fn escalation_prefers_run0_then_pkexec_then_sudo() {
        assert_eq!(escalation_tool(|_| true), Some("run0"));
        assert_eq!(escalation_tool(|tool| tool != "run0"), Some("pkexec"));
        assert_eq!(escalation_tool(|tool| tool == "sudo"), Some("sudo"));
        assert_eq!(escalation_tool(|_| false), None);
    }

    #[test]
    fn terminal_candidates_include_known_terminals() {
        let candidates = terminal_candidates("echo hi");
        let names: Vec<&str> = candidates.iter().map(|(p, _)| p.as_str()).collect();
        assert!(names.contains(&"xdg-terminal-exec"));
        assert!(names.contains(&"konsole"));
        assert!(names.contains(&"gnome-terminal"));
        assert!(names.contains(&"kitty"));
        assert!(names.contains(&"alacritty"));
        assert!(names.iter().any(|n| n.ends_with("xterm")));
    }
}
