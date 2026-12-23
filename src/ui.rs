use eframe::egui;

use crate::autostart;
use crate::config::{Config, MIN_INTERVAL_SECS};

const MAX_INTERVAL_SECS: u64 = 24 * 3600;

/// Opens the settings window. Changes are saved when the user clicks "Salvar".
pub fn run_settings() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Pacman Notifier")
            .with_inner_size([380.0, 260.0])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Pacman Notifier",
        options,
        Box::new(|_cc| {
            Ok(Box::new(SettingsApp {
                config: Config::load(),
                autostart: autostart::is_enabled(),
                error: None,
            }))
        }),
    )
}

struct SettingsApp {
    config: Config,
    autostart: bool,
    error: Option<String>,
}

impl eframe::App for SettingsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Pacman Notifier");
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.label("Intervalo entre verificações (segundos):");
                ui.add(
                    egui::DragValue::new(&mut self.config.interval_secs)
                        .range(MIN_INTERVAL_SECS..=MAX_INTERVAL_SECS)
                        .speed(10),
                );
            });
            ui.add_space(8.0);

            ui.checkbox(&mut self.config.notify, "Notificar atualizações");
            ui.checkbox(
                &mut self.config.show_package_list,
                "Mostrar lista de pacotes no menu",
            );
            ui.checkbox(&mut self.autostart, "Iniciar automaticamente com a sessão");

            ui.add_space(12.0);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.horizontal(|ui| {
                if ui.button("Salvar").clicked() {
                    match save(&self.config, self.autostart) {
                        Ok(()) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                        Err(e) => self.error = Some(format!("Falha ao salvar: {e}")),
                    }
                }
                if ui.button("Cancelar").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    }
}

fn save(config: &Config, autostart_enabled: bool) -> std::io::Result<()> {
    config.save()?;
    autostart::set_enabled(autostart_enabled)
}
