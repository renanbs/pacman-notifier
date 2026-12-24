use std::time::Instant;

use tokio::sync::mpsc::UnboundedSender;

use crate::checker::Update;
use crate::config::Config;
use crate::distro::DistroKind;

#[derive(Debug)]
pub enum Command {
    CheckNow,
    UpdateNow,
    OpenGarudaToolbox,
    Settings,
    About,
    Quit,
}

pub struct Tray {
    pub updates: Vec<Update>,
    pub last_check: Option<Instant>,
    pub checking: bool,
    pub checking_phase: u8,
    pub config: Config,
    pub distro_kind: DistroKind,
    pub cmd_tx: UnboundedSender<Command>,
}

/// dbusmenu treats a single underscore as a mnemonic marker.
fn escape_mnemonic(s: &str) -> String {
    s.replace('_', "__")
}


fn ago(t: Instant) -> String {
    let secs = t.elapsed().as_secs();
    if secs < 60 {
        "just now".to_string()
    } else if secs < 3600 {
        format!("{} min ago", secs / 60)
    } else {
        format!("{} h ago", secs / 3600)
    }
}

fn garuda_toolbox_item_visible(distro_kind: DistroKind) -> bool {
    distro_kind == DistroKind::Garuda
}

fn updates_text(count: usize) -> String {
    match count {
        0 => "All up to date".to_string(),
        1 => "1 update available".to_string(),
        n => format!("{n} updates available"),
    }
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "pacman-notifier".to_string()
    }

    fn title(&self) -> String {
        "Pacman Notifier".to_string()
    }

    fn icon_name(&self) -> String {
        "pacman".to_string()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        if self.checking {
            crate::icon::checking_icons(!self.updates.is_empty(), self.checking_phase)
        } else {
            crate::icon::icons(!self.updates.is_empty()).to_vec()
        }
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let description = if self.checking {
            "Checking for updates…".to_string()
        } else if self.updates.is_empty() {
            match self.last_check {
                Some(t) => format!("All up to date\nLast check: {}", ago(t)),
                None => "Waiting for the first check…".to_string(),
            }
        } else {
            let mut text = updates_text(self.updates.len());
            if let Some(t) = self.last_check {
                text.push_str(&format!("\nLast check: {}", ago(t)));
            }
            text
        };
        ksni::ToolTip {
            icon_pixmap: self.icon_pixmap(),
            title: "Pacman Notifier".to_string(),
            description,
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;

        let header = if self.checking {
            "Checking…".to_string()
        } else {
            updates_text(self.updates.len())
        };

        let mut items: Vec<ksni::MenuItem<Self>> = vec![
            StandardItem {
                label: header,
                enabled: false,
                ..Default::default()
            }
            .into(),
        ];

        if self.config.show_package_list && !self.updates.is_empty() {
            let total = self.updates.len();
            let limit = if self.config.max_packages_in_menu == 0 {
                total
            } else {
                self.config.max_packages_in_menu.min(total)
            };
            let mut submenu: Vec<ksni::MenuItem<Self>> = self
                .updates
                .iter()
                .take(limit)
                .map(|u| {
                    StandardItem {
                        label: escape_mnemonic(&u.label()),
                        enabled: false,
                        ..Default::default()
                    }
                    .into()
                })
                .collect();
            if limit < total {
                submenu.push(
                    StandardItem {
                        label: format!("… and {} more", total - limit),
                        enabled: false,
                        ..Default::default()
                    }
                    .into(),
                );
            }
            items.push(
                SubMenu {
                    label: "Updates".to_string(),
                    submenu,
                    ..Default::default()
                }
                .into(),
            );
        }

        items.push(ksni::MenuItem::Separator);
        items.push(
            StandardItem {
                label: "Update now".to_string(),
                icon_name: "system-software-update".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.cmd_tx.send(Command::UpdateNow);
                }),
                ..Default::default()
            }
            .into(),
        );
        if garuda_toolbox_item_visible(self.distro_kind) {
            items.push(
                StandardItem {
                    label: "Open Garuda Toolbox".to_string(),
                    icon_name: "applications-system".to_string(),
                    activate: Box::new(|this: &mut Self| {
                        let _ = this.cmd_tx.send(Command::OpenGarudaToolbox);
                    }),
                    ..Default::default()
                }
                .into(),
            );
        }
        items.push(
            StandardItem {
                label: "Check now".to_string(),
                icon_name: "view-refresh".to_string(),
                enabled: !self.checking,
                activate: Box::new(|this: &mut Self| {
                    let _ = this.cmd_tx.send(Command::CheckNow);
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "Settings…".to_string(),
                icon_name: "preferences-system".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.cmd_tx.send(Command::Settings);
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "About".to_string(),
                icon_name: "help-about".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.cmd_tx.send(Command::About);
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "Quit".to_string(),
                icon_name: "application-exit".to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.cmd_tx.send(Command::Quit);
                }),
                ..Default::default()
            }
            .into(),
        );

        items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn underscores_are_escaped() {
        assert_eq!(escape_mnemonic("my_pkg 1.0_1"), "my__pkg 1.0__1");
        assert_eq!(escape_mnemonic("no underscore"), "no underscore");
    }

    #[test]
    fn update_count_is_pluralized() {
        assert_eq!(updates_text(0), "All up to date");
        assert_eq!(updates_text(1), "1 update available");
        assert_eq!(updates_text(3), "3 updates available");
    }

    #[test]
    fn tray_menu_renders_garuda_toolbox_only_on_garuda() {
        let garuda = crate::distro::parse_os_release("ID=garuda\nID_LIKE=arch\n");
        let arch_derivative =
            crate::distro::parse_os_release("ID=endeavouros\nID_LIKE=arch\n");
        let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut tray = Tray {
            updates: Vec::new(),
            last_check: None,
            checking: false,
            checking_phase: 0,
            config: Config::default(),
            distro_kind: garuda.kind(),
            cmd_tx,
        };

        let garuda_menu = <Tray as ksni::Tray>::menu(&tray);
        assert!(garuda_menu.iter().any(|item| matches!(
            item,
            ksni::MenuItem::Standard(item) if item.label == "Open Garuda Toolbox"
        )));

        tray.distro_kind = arch_derivative.kind();
        let other_menu = <Tray as ksni::Tray>::menu(&tray);
        assert!(!other_menu.iter().any(|item| matches!(
            item,
            ksni::MenuItem::Standard(item) if item.label == "Open Garuda Toolbox"
        )));
    }

    #[test]
    fn garuda_toolbox_menu_item_dispatches_open_command() {
        let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel();
        let mut tray = Tray {
            updates: Vec::new(),
            last_check: None,
            checking: false,
            checking_phase: 0,
            config: Config::default(),
            distro_kind: DistroKind::Garuda,
            cmd_tx,
        };
        let menu = <Tray as ksni::Tray>::menu(&tray);
        let item = menu
            .iter()
            .find_map(|item| match item {
                ksni::MenuItem::Standard(item) if item.label == "Open Garuda Toolbox" => {
                    Some(item)
                }
                _ => None,
            })
            .expect("Garuda tray menu should include Toolbox");

        (item.activate)(&mut tray);

        assert!(matches!(
            cmd_rx.try_recv(),
            Ok(Command::OpenGarudaToolbox)
        ));
    }
}
