use std::time::Instant;

use tokio::sync::mpsc::UnboundedSender;

use crate::checker::Update;
use crate::config::Config;

#[derive(Debug)]
pub enum Command {
    CheckNow,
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
    pub cmd_tx: UnboundedSender<Command>,
}

/// dbusmenu treats a single underscore as a mnemonic marker.
fn escape_mnemonic(s: &str) -> String {
    s.replace('_', "__")
}


fn ago(t: Instant) -> String {
    let secs = t.elapsed().as_secs();
    if secs < 60 {
        "agora mesmo".to_string()
    } else if secs < 3600 {
        format!("há {} min", secs / 60)
    } else {
        format!("há {} h", secs / 3600)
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
            "Verificando atualizações…".to_string()
        } else if self.updates.is_empty() {
            match self.last_check {
                Some(t) => format!("Tudo atualizado\nÚltima verificação: {}", ago(t)),
                None => "Aguardando primeira verificação…".to_string(),
            }
        } else {
            let mut text = format!("{} atualização(ões) disponível(is)", self.updates.len());
            if let Some(t) = self.last_check {
                text.push_str(&format!("\nÚltima verificação: {}", ago(t)));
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
            "Verificando…".to_string()
        } else if self.updates.is_empty() {
            "Tudo atualizado".to_string()
        } else {
            format!("{} atualização(ões) disponível(is)", self.updates.len())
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
            items.push(
                SubMenu {
                    label: "Atualizações".to_string(),
                    submenu: self
                        .updates
                        .iter()
                        .map(|u| {
                            StandardItem {
                                label: escape_mnemonic(&u.label()),
                                enabled: false,
                                ..Default::default()
                            }
                            .into()
                        })
                        .collect(),
                    ..Default::default()
                }
                .into(),
            );
        }

        items.push(ksni::MenuItem::Separator);
        items.push(
            StandardItem {
                label: "Verificar agora".to_string(),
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
                label: "Configurações…".to_string(),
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
                label: "Sobre".to_string(),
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
                label: "Sair".to_string(),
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
        assert_eq!(escape_mnemonic("sem underscore"), "sem underscore");
    }


}
