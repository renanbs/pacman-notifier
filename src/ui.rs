use eframe::egui;

use crate::autostart;
use crate::config::{Config, MIN_INTERVAL_SECS, parse_ignored};

const MAX_INTERVAL_SECS: u64 = 24 * 3600;
const REPOSITORY: &str = "https://github.com/renanbs/pacman-notifier";

/// Opens the settings window. Changes are saved when the user clicks "Salvar".
pub fn run_settings() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Pacman Notifier")
            .with_inner_size([420.0, 360.0])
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
            ui.label(egui::RichText::new(format!("versão {}", env!("CARGO_PKG_VERSION"))).weak());
            ui.add_space(10.0);

            ui.label(egui::RichText::new("Verificação").strong());
            ui.horizontal(|ui| {
                ui.label("Intervalo (segundos):").on_hover_text(
                    "De quanto em quanto tempo o pacman é consultado. Mínimo de 60 segundos.",
                );
                ui.add(
                    egui::DragValue::new(&mut self.config.interval_secs)
                        .range(MIN_INTERVAL_SECS..=MAX_INTERVAL_SECS)
                        .speed(10),
                )
                .on_hover_text("Arraste ou clique para editar. Vale a partir da próxima checagem.");
            });
            ui.add_space(10.0);

            ui.label(egui::RichText::new("Avisos e menu").strong());
            ui.checkbox(&mut self.config.notify, "Notificar atualizações")
                .on_hover_text("Mostra uma notificação do sistema quando novas atualizações aparecem.");
            ui.checkbox(&mut self.config.show_package_list, "Mostrar lista de pacotes no menu")
                .on_hover_text("Inclui os pacotes pendentes no submenu da bandeja.");
            ui.horizontal(|ui| {
                ui.label("Ignorar pacotes:");
                ui.add(egui::TextEdit::singleline(&mut self.ignored).desired_width(180.0))
                    .on_hover_text(
                        "Nomes separados por vírgula que não contam como atualização (ex.: linux, firefox).",
                    );
            });
            ui.add_space(10.0);

            ui.label(egui::RichText::new("Sessão").strong());
            ui.checkbox(&mut self.autostart, "Iniciar automaticamente com a sessão")
                .on_hover_text(
                    "Cria ~/.config/autostart/pacman-notifier.desktop para abrir junto com o desktop.",
                );

            ui.add_space(14.0);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.horizontal(|ui| {
                if ui.button("Salvar").clicked() {
                    self.config.ignored = parse_ignored(&self.ignored);
                    match save(&self.config, self.autostart) {
                        Ok(()) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                        Err(e) => self.error = Some(format!("Falha ao salvar: {e}")),
                    }
                }
                if ui.button("Cancelar").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if ui.button("Restaurar padrões").clicked() {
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
