use std::io;
use std::path::{Path, PathBuf};

/// XDG autostart entry, read by KDE, GNOME, Cinnamon, XFCE, etc.
pub fn desktop_path() -> Option<PathBuf> {
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };
    Some(base.join("autostart").join("pacman-notifier.desktop"))
}

pub fn is_enabled() -> bool {
    desktop_path().is_some_and(|path| path.exists())
}

/// Creates or removes the autostart entry.
pub fn set_enabled(enabled: bool) -> io::Result<()> {
    let path = desktop_path().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "diretório de configuração não encontrado")
    })?;
    if enabled {
        write_entry(&path, &std::env::current_exe()?)
    } else {
        remove_entry(&path)
    }
}

fn write_entry(path: &Path, exe: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(
        path,
        format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name=Pacman Notifier\n\
             Comment=Notificador de atualizações do pacman\n\
             Exec={}\n\
             Icon=pacman\n\
             Terminal=false\n\
             X-GNOME-Autostart-enabled=true\n",
            quote_exec(&exe.to_string_lossy())
        ),
    )
}

fn remove_entry(path: &Path) -> io::Result<()> {
    if path.exists() {
        std::fs::remove_file(path)
    } else {
        Ok(())
    }
}

/// Quotes a path for the Exec key of a desktop entry.
fn quote_exec(path: &str) -> String {
    if path.chars().any(|c| c.is_whitespace() || "\"'\\$`".contains(c)) {
        format!("\"{}\"", path.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        path.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_is_quoted_only_when_needed() {
        assert_eq!(quote_exec("/usr/bin/pacman-notifier"), "/usr/bin/pacman-notifier");
        assert_eq!(quote_exec("/home/me/bin/pacman notifier"), "\"/home/me/bin/pacman notifier\"");
        assert_eq!(quote_exec("/tmp/a\"b"), "\"/tmp/a\\\"b\"");
    }

    #[test]
    fn entry_is_written_and_removed() {
        let path = std::env::temp_dir()
            .join(format!("pacman-notifier-autostart-{}", std::process::id()))
            .join("pacman-notifier.desktop");
        write_entry(&path, Path::new("/usr/bin/pacman-notifier")).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("Exec=/usr/bin/pacman-notifier\n"));
        assert!(text.contains("Type=Application\n"));
        remove_entry(&path).unwrap();
        assert!(!path.exists());
        std::fs::remove_dir(path.parent().unwrap()).unwrap();
        // removing a missing entry is not an error
        remove_entry(&path).unwrap();
    }
}
