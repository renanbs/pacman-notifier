use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistroKind {
    Garuda,
    Manjaro,
    Arch,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DistroInfo {
    pub id: String,
    pub id_like: String,
    pub name: String,
    pub pretty_name: String,
}

impl DistroInfo {
    pub fn kind(&self) -> DistroKind {
        match self.id.as_str() {
            "garuda" => DistroKind::Garuda,
            "manjaro" => DistroKind::Manjaro,
            "arch" => DistroKind::Arch,
            _ if self.id_like.split_whitespace().any(|v| v == "arch") => DistroKind::Other,
            _ => DistroKind::Other,
        }
    }

    pub fn display_name(&self) -> &str {
        if !self.pretty_name.is_empty() {
            &self.pretty_name
        } else if !self.name.is_empty() {
            &self.name
        } else if !self.id.is_empty() {
            &self.id
        } else {
            "Unknown Linux"
        }
    }

}

pub fn detect() -> DistroInfo {
    read_os_release("/etc/os-release").or_else(|| read_os_release("/usr/lib/os-release")).unwrap_or_else(|| DistroInfo {
        id: String::new(),
        id_like: String::new(),
        name: String::new(),
        pretty_name: String::new(),
    })
}

fn read_os_release(path: &str) -> Option<DistroInfo> {
    let text = fs::read_to_string(Path::new(path)).ok()?;
    Some(parse_os_release(&text))
}

pub fn parse_os_release(text: &str) -> DistroInfo {
    let mut id = String::new();
    let mut id_like = String::new();
    let mut name = String::new();
    let mut pretty_name = String::new();

    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = unquote(value.trim());
        match key.trim() {
            "ID" => id = value.to_ascii_lowercase(),
            "ID_LIKE" => id_like = value.to_ascii_lowercase(),
            "NAME" => name = value,
            "PRETTY_NAME" => pretty_name = value,
            _ => {}
        }
    }

    DistroInfo { id, id_like, name, pretty_name }
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        let first = bytes[0] as char;
        let last = bytes[value.len() - 1] as char;
        if (first == '"' && last == '"') || (first == '\'' && last == '\'') {
            return value[1..value.len() - 1].to_string();
        }
    }
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_garuda_os_release() {
        let info = parse_os_release(
            "NAME=\"Garuda Linux\"\nPRETTY_NAME=\"Garuda Linux\"\nID=garuda\nID_LIKE=arch\n",
        );
        assert_eq!(info.id, "garuda");
        assert_eq!(info.id_like, "arch");
        assert_eq!(info.kind(), DistroKind::Garuda);
        assert_eq!(info.display_name(), "Garuda Linux");
    }

    #[test]
    fn parses_manjaro() {
        let info = parse_os_release("ID=manjaro\nID_LIKE=arch\nPRETTY_NAME=\"Manjaro Linux\"\n");
        assert_eq!(info.kind(), DistroKind::Manjaro);
        assert_eq!(info.display_name(), "Manjaro Linux");
    }

    #[test]
    fn parses_plain_arch() {
        let info = parse_os_release("ID=arch\nNAME=\"Arch Linux\"\nPRETTY_NAME=\"Arch Linux\"\n");
        assert_eq!(info.kind(), DistroKind::Arch);
    }

    #[test]
    fn unknown_arch_derivative_detected() {
        let info = parse_os_release("ID=endeavouros\nID_LIKE=arch\nPRETTY_NAME=\"EndeavourOS\"\n");
        assert_eq!(info.kind(), DistroKind::Other);
        assert_eq!(info.display_name(), "EndeavourOS");
    }

    #[test]
    fn unknown_non_arch() {
        let info = parse_os_release("ID=ubuntu\nID_LIKE=debian\nPRETTY_NAME=\"Ubuntu\"\n");
        assert_eq!(info.kind(), DistroKind::Other);
    }

    #[test]
    fn missing_fields_fallback() {
        let info = parse_os_release("");
        assert_eq!(info.display_name(), "Unknown Linux");
    }
}
