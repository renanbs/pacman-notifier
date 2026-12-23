use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    pub name: String,
    pub old: String,
    pub new: String,
}

impl Update {
    pub fn label(&self) -> String {
        if self.new.is_empty() {
            format!("{} {}", self.name, self.old)
        } else {
            format!("{} {} → {}", self.name, self.old, self.new)
        }
    }

    pub fn signature(&self) -> String {
        format!("{} {} {}", self.name, self.old, self.new)
    }
}

/// Check for pending updates without holding the pacman lock.
///
/// Prefers `checkupdates` (pacman-contrib), which works on a temporary copy of
/// the sync databases; falls back to `pacman -Qu` when it is not installed.
pub fn check_updates() -> Result<Vec<Update>, String> {
    match run_checkupdates() {
        Ok(updates) => Ok(updates),
        Err(RunError::NotFound) => run_pacman_qu(),
        Err(RunError::Failed(msg)) => Err(msg),
    }
}

enum RunError {
    NotFound,
    Failed(String),
}

fn run_checkupdates() -> Result<Vec<Update>, RunError> {
    let output = Command::new("checkupdates").output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            RunError::NotFound
        } else {
            RunError::Failed(format!("checkupdates: {e}"))
        }
    })?;
    let updates = parse_updates(&String::from_utf8_lossy(&output.stdout));
    // checkupdates: 0 = updates available, 2 = no updates, anything else = error
    match output.status.code() {
        Some(0) | Some(2) => Ok(updates),
        _ => Err(RunError::Failed(format!(
            "checkupdates falhou: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))),
    }
}

fn run_pacman_qu() -> Result<Vec<Update>, String> {
    let output = Command::new("pacman")
        .arg("-Qu")
        .output()
        .map_err(|e| format!("pacman -Qu: {e}"))?;
    // pacman -Qu exits 1 when there is nothing to upgrade
    match output.status.code() {
        Some(0) | Some(1) => Ok(parse_updates(&String::from_utf8_lossy(&output.stdout))),
        _ => Err(format!(
            "pacman -Qu falhou: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )),
    }
}

/// Repository updates plus AUR updates when `aur` is enabled.
pub fn check_all(aur: bool) -> Result<Vec<Update>, String> {
    let mut updates = check_updates()?;
    if aur {
        match check_aur_updates() {
            Ok(mut aur_updates) => updates.append(&mut aur_updates),
            Err(e) => eprintln!("AUR check failed: {e}"),
        }
    }
    Ok(updates)
}

/// Foreign (AUR) updates via paru or yay, whichever is installed.
pub fn check_aur_updates() -> Result<Vec<Update>, String> {
    for helper in ["paru", "yay"] {
        match Command::new(helper).arg("-Qua").output() {
            Ok(output) => {
                // helpers exit 1 when there is nothing to upgrade
                if !output.status.success() && output.status.code() != Some(1) {
                    return Err(format!(
                        "{helper} -Qua failed: {}",
                        String::from_utf8_lossy(&output.stderr).trim()
                    ));
                }
                return Ok(parse_updates(&String::from_utf8_lossy(&output.stdout)));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{helper}: {e}")),
        }
    }
    Err("no AUR helper found (paru or yay)".to_string())
}

pub fn parse_updates(output: &str) -> Vec<Update> {
    output.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<Update> {
    let line = line.trim();
    if line.is_empty() || line.starts_with("::") || line.starts_with("error") || line.starts_with("warning") {
        return None;
    }
    let mut fields = line.split_whitespace();
    let name = fields.next()?;
    let rest: Vec<&str> = fields.collect();
    if rest.is_empty() {
        return None;
    }
    let (old, new) = match rest.iter().position(|f| *f == "->") {
        Some(i) if i + 1 < rest.len() => (rest[..i].join(" "), rest[i + 1..].join(" ")),
        _ => (rest.join(" "), String::new()),
    };
    Some(Update {
        name: name.to_string(),
        old,
        new,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_checkupdates_output() {
        let out = "blas 3.12.1-2 -> 3.12.1-3\nflac 1.5.0-1 -> 1.5.0-2\n";
        let updates = parse_updates(out);
        assert_eq!(updates.len(), 2);
        assert_eq!(updates[0].name, "blas");
        assert_eq!(updates[0].old, "3.12.1-2");
        assert_eq!(updates[0].new, "3.12.1-3");
        assert_eq!(updates[1].label(), "flac 1.5.0-1 → 1.5.0-2");
    }

    #[test]
    fn parses_pacman_qu_plain_output() {
        let updates = parse_updates("linux 6.12.1.arch1-1\n");
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].old, "6.12.1.arch1-1");
        assert_eq!(updates[0].new, "");
        assert_eq!(updates[0].label(), "linux 6.12.1.arch1-1");
    }

    #[test]
    fn skips_noise_and_empty_lines() {
        let out = "\n:: algum aviso\nwarning: cuidado\nerror: falha\n";
        assert!(parse_updates(out).is_empty());
    }

    #[test]
    fn signature_distinguishes_versions() {
        let a = Update { name: "x".into(), old: "1".into(), new: "2".into() };
        let b = Update { name: "x".into(), old: "1".into(), new: "3".into() };
        assert_ne!(a.signature(), b.signature());
    }
}
