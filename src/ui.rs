use eframe::egui;

use crate::autostart;
use crate::config::{Config, MIN_INTERVAL_SECS, parse_ignored};

const MAX_INTERVAL_SECS: u64 = 24 * 3600;
const REPOSITORY: &str = "https://github.com/renanbs/pacman-notifier";
const PRESETS: [(&str, u64); 4] = [("15 min", 900), ("1 h", 3600), ("6 h", 21600), ("24 h", 86400)];

/// Opens the settings window. Changes are saved when the user clicks "Save".
pub fn run_settings() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Pacman Notifier")
            .with_inner_size([440.0, 420.0])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Pacman Notifier",
        options,
        Box::new(|_cc| {
            let config = Config::load();
            Ok(Box::new(SettingsApp {
                ignored: config.ignored.join(", "),
                autostart: autostart::is_enabled(),
                config,
                error: None,
            }))
        }),
    )
}

struct SettingsApp {
    config: Config,
    autostart: bool,
    /// Comma-separated editor for `config.ignored`.
    ignored: String,
    error: Option<String>,
}

impl eframe::App for SettingsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Pacman Notifier");
            ui.label(egui::RichText::new(format!("version {}", env!("CARGO_PKG_VERSION"))).weak());
            ui.add_space(10.0);

            ui.label(egui::RichText::new("Checking").strong());
            ui.horizontal(|ui| {
                ui.label("Interval:").on_hover_text(
                    "How often pacman is queried. Minimum of 60 seconds.",
                );
                for (label, secs) in PRESETS {
                    if ui.selectable_label(self.config.interval_secs == secs, label).clicked() {
                        self.config.interval_secs = secs;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Custom (seconds):");
                ui.add(
                    egui::DragValue::new(&mut self.config.interval_secs)
                        .range(MIN_INTERVAL_SECS..=MAX_INTERVAL_SECS)
                        .speed(10),
                )
                .on_hover_text("Drag or click to edit. Applies from the next check on.");
            });
            ui.add_space(10.0);

            ui.label(egui::RichText::new("Alerts & menu").strong());
            ui.checkbox(&mut self.config.notify, "Notify about updates")
                .on_hover_text("Shows a desktop notification when new updates appear.");
            ui.checkbox(&mut self.config.show_package_list, "Show package list in menu")
                .on_hover_text("Includes pending packages in the tray submenu.");
            ui.horizontal(|ui| {
                ui.label("Max packages in menu:")
                    .on_hover_text("0 shows every pending package.");
                ui.add(
                    egui::DragValue::new(&mut self.config.max_packages_in_menu).range(0..=200),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Ignored packages:");
                ui.add(egui::TextEdit::singleline(&mut self.ignored).desired_width(180.0))
                    .on_hover_text(
                        "Comma-separated names that do not count as updates (e.g. linux, firefox).",
                    );
            });
            ui.checkbox(&mut self.config.aur, "Include AUR updates (paru/yay)")
                .on_hover_text("Also runs paru -Qua or yay -Qua, when one of them is installed.");
            ui.add_space(10.0);

            ui.label(egui::RichText::new("Session").strong());
            ui.checkbox(&mut self.autostart, "Start automatically with the session")
                .on_hover_text(
                    "Creates ~/.config/autostart/pacman-notifier.desktop so it opens with the desktop.",
                );

            ui.add_space(14.0);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.horizontal(|ui| {
                if ui.button("Save").clicked() {
                    self.config.ignored = parse_ignored(&self.ignored);
                    match save(&self.config, self.autostart) {
                        Ok(()) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                        Err(e) => self.error = Some(format!("Could not save: {e}")),
                    }
                }
                if ui.button("Cancel").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if ui.button("Restore defaults").clicked() {
                    self.config = Config::default();
                    self.ignored.clear();
                    self.autostart = false;
                }
            });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.hyperlink_to("github.com/renanbs/pacman-notifier", REPOSITORY);
            });
        });
    }
}

fn save(config: &Config, autostart_enabled: bool) -> std::io::Result<()> {
    config.save()?;
    autostart::set_enabled(autostart_enabled)
}
