use std::path::{Path, PathBuf};

pub const MIN_INTERVAL_SECS: u64 = 60;
pub const DEFAULT_INTERVAL_SECS: u64 = 3600;

/// Minimal `chave = valor` configuration, stored at
/// `$XDG_CONFIG_HOME/pacman-notifier/config.toml` (or `~/.config/...`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub interval_secs: u64,
    pub notify: bool,
    pub show_package_list: bool,
    pub max_packages_in_menu: usize,
    pub ignored: Vec<String>,
    pub aur: bool,
    pub update_action: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            interval_secs: DEFAULT_INTERVAL_SECS,
            notify: true,
            show_package_list: true,
            max_packages_in_menu: 10,
            ignored: Vec::new(),
            aur: false,
            update_action: "auto".to_string(),
        }
    }
}

impl Config {
    pub fn path() -> Option<PathBuf> {
        let base = match std::env::var_os("XDG_CONFIG_HOME") {
            Some(dir) => PathBuf::from(dir),
            None => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
        };
        Some(base.join("pacman-notifier").join("config.toml"))
    }

    pub fn load() -> Self {
        match Self::path().and_then(|path| std::fs::read_to_string(path).ok()) {
            Some(text) => Self::parse(&text),
            None => Self::default(),
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut config = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split('#').next().unwrap_or("").split_once('=') else {
                continue;
            };
            match key.trim() {
                "interval_secs" => {
                    if let Ok(secs) = value.trim().parse::<u64>() {
                        if secs >= MIN_INTERVAL_SECS {
                            config.interval_secs = secs;
                        }
                    }
                }
                "notify" => {
                    if let Some(notify) = parse_bool(value) {
                        config.notify = notify;
                    }
                }
                "show_package_list" => {
                    if let Some(show) = parse_bool(value) {
                        config.show_package_list = show;
                    }
                }
                "max_packages_in_menu" => {
                    if let Ok(max) = value.trim().parse::<usize>() {
                        config.max_packages_in_menu = max;
                    }
                }
                "ignored" => config.ignored = parse_ignored(value),
                "aur" => {
                    if let Some(aur) = parse_bool(value) {
                        config.aur = aur;
                    }
                }
                "update_action" => {
                    let value = value.trim();
                    if !value.is_empty() {
                        config.update_action = value.to_string();
                    }
                }
                _ => {}
            }
        }
        config
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::path().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "diretório de configuração não encontrado")
        })?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        write_to(&path, self)
    }
}

/// Comma-separated package names, e.g. `linux, firefox`.
pub fn parse_ignored(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(String::from)
        .collect()
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Rewrites only the known keys, preserving everything else the user may have
/// in the file (comments, unknown keys) and appending missing ones.
fn write_to(path: &Path, config: &Config) -> std::io::Result<()> {
    let existing = std::fs::read_to_string(path).unwrap_or_default();
    let entries = [
        ("interval_secs", config.interval_secs.to_string()),
        ("notify", config.notify.to_string()),
        ("show_package_list", config.show_package_list.to_string()),
        ("max_packages_in_menu", config.max_packages_in_menu.to_string()),
        ("ignored", config.ignored.join(", ")),
        ("aur", config.aur.to_string()),
        ("update_action", config.update_action.clone()),
    ];
    let mut seen = [false; 7];
    let mut out = String::new();
    for line in existing.lines() {
        let key = line
            .split('#')
            .next()
            .unwrap_or("")
            .split_once('=')
            .map(|(key, _)| key.trim().to_string());
        match key
            .as_deref()
            .and_then(|key| entries.iter().position(|(name, _)| *name == key))
        {
            Some(i) => {
                if !seen[i] {
                    out.push_str(&format!("{} = {}\n", entries[i].0, entries[i].1));
                    seen[i] = true;
                }
            }
            None => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    for (i, (name, value)) in entries.iter().enumerate() {
        if !seen[i] {
            out.push_str(&format!("{name} = {value}\n"));
        }
    }
    std::fs::write(path, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_interval() {
        assert_eq!(Config::parse("interval_secs = 120\n").interval_secs, 120);
        assert_eq!(Config::parse("  interval_secs=600  # comentário\n").interval_secs, 600);
    }

    #[test]
    fn defaults_when_missing_invalid_or_too_small() {
        assert_eq!(Config::parse("").interval_secs, DEFAULT_INTERVAL_SECS);
        assert_eq!(Config::parse("interval_secs = abc").interval_secs, DEFAULT_INTERVAL_SECS);
        assert_eq!(Config::parse("interval_secs = 5").interval_secs, DEFAULT_INTERVAL_SECS);
        assert_eq!(Config::parse("outra_chave = 10").interval_secs, DEFAULT_INTERVAL_SECS);
    }

    #[test]
    fn parses_ignored_packages() {
        let config = Config::parse("ignored = linux, firefox , ,foo\n");
        assert_eq!(config.ignored, ["linux", "firefox", "foo"]);
        assert_eq!(Config::parse("ignored = \n").ignored, Vec::<String>::new());
    }

    #[test]
    fn parses_aur_and_menu_limit() {
        let config = Config::parse("aur = true\nmax_packages_in_menu = 3\n");
        assert!(config.aur);
        assert_eq!(config.max_packages_in_menu, 3);
        let config = Config::parse("aur = nope\nmax_packages_in_menu = x\n");
        assert!(!config.aur);
        assert_eq!(config.max_packages_in_menu, 10);
    }

    #[test]
    fn parses_booleans() {
        let config = Config::parse("notify = false\nshow_package_list = false\n");
        assert!(!config.notify);
        assert!(!config.show_package_list);
        let config = Config::parse("notify = talvez\nshow_package_list = 0\n");
        assert!(config.notify);
        assert!(config.show_package_list);
    }

    fn temp_path() -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "pacman-notifier-test-{}-{:?}.toml",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn parses_update_action() {
        assert_eq!(Config::parse("update_action = garuda-toolbox\n").update_action, "garuda-toolbox");
        assert_eq!(Config::parse("update_action = pamac\n").update_action, "pamac");
        assert_eq!(Config::parse("update_action = pacman-terminal\n").update_action, "pacman-terminal");
        assert_eq!(Config::parse("update_action =   \n").update_action, "auto");
        assert_eq!(Config::parse("").update_action, "auto");
    }

    #[test]
    fn write_replaces_known_keys_and_keeps_the_rest() {
        let path = temp_path();
        std::fs::write(&path, "# config\ninterval_secs = 3600\noutra = 1\nnotify = true\n").unwrap();
        let config = Config {
            interval_secs: 120,
            notify: false,
            show_package_list: true,
            max_packages_in_menu: 5,
            ignored: vec!["linux".to_string(), "firefox".to_string()],
            aur: true,
            update_action: "garuda-toolbox".to_string(),
        };
        write_to(&path, &config).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            text,
            "# config\ninterval_secs = 120\noutra = 1\nnotify = false\nshow_package_list = true\nmax_packages_in_menu = 5\nignored = linux, firefox\naur = true\nupdate_action = garuda-toolbox\n"
        );
    }

    #[test]
    fn write_appends_missing_keys() {
        let path = temp_path();
        let config = Config {
            interval_secs: 90,
            notify: true,
            show_package_list: false,
            max_packages_in_menu: 10,
            ignored: Vec::new(),
            aur: false,
            update_action: "auto".to_string(),
        };
        write_to(&path, &config).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            text,
            "interval_secs = 90\nnotify = true\nshow_package_list = false\nmax_packages_in_menu = 10\nignored = \naur = false\nupdate_action = auto\n"
        );
    }
}
