use rune::tok::{self, Theme, radius, type_};
use rune::{AppSpec, Color, Cx, El, Icon, TextEdit, Tx, col, el, icon, row, text, text_input};

static CHECK: Icon = Icon {
    name: "settings-check",
    view: 16.0,
    body: r#"<path d="M6.6 11.7 3.3 8.4l1.2-1.2 2.1 2.1 4.4-4.4 1.2 1.2z" fill="currentColor"/>"#,
};

static APP_ICON: Icon = Icon {
    name: "pacman-notifier",
    view: 16.0,
    body: r#"<path fill-rule="evenodd" d="M8 8 L14.06 4.5 A7 7 0 1 0 14.06 11.5 Z M9.9 5.2A0.9 0.9 0 1 0 8.1 5.2A0.9 0.9 0 1 0 9.9 5.2Z" fill="currentColor"/><circle cx="13.2" cy="8" r="0.75" fill="currentColor"/><circle cx="14.9" cy="8" r="0.5" fill="currentColor" opacity="0.55"/>"#,
};

fn srgb(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn color_srgb(r: u8, g: u8, b: u8) -> Color {
    Color { r: srgb(r), g: srgb(g), b: srgb(b), a: 1.0 }
}

use crate::autostart;
use crate::config::{Config, MIN_INTERVAL_SECS, parse_ignored};

const REPOSITORY: &str = "https://github.com/renanbs/pacman-notifier";
const PRESETS: [(&str, u64); 4] = [("15 min", 900), ("1 h", 3600), ("6 h", 21600), ("24 h", 86400)];

struct SettingsState {
    config: Config,
    autostart: bool,
    interval: TextEdit,
    ignored: TextEdit,
    max_packages: TextEdit,
}

impl SettingsState {
    fn new() -> Self {
        let config = Config::load();
        let interval = TextEdit::new(config.interval_secs.to_string());
        let ignored = TextEdit::new(config.ignored.join(", "));
        let max_packages = TextEdit::new(config.max_packages_in_menu.to_string());
        Self {
            config,
            autostart: autostart::is_enabled(),
            interval,
            ignored,
            max_packages,
        }
    }

    fn save(&mut self) {
        if let Ok(secs) = self.interval.text.trim().parse::<u64>() {
            self.config.interval_secs = secs.max(MIN_INTERVAL_SECS);
        }
        if let Ok(max) = self.max_packages.text.trim().parse::<usize>() {
            self.config.max_packages_in_menu = max;
        }
        self.config.ignored = parse_ignored(&self.ignored.text);
        let _ = self.config.save();
        let _ = autostart::set_enabled(self.autostart);
    }
}

/// Opens the settings window. Changes are saved when the user clicks "Save".
pub fn run_settings() {
    rune::run(AppSpec::<SettingsState> {
        ..AppSpec::new("Pacman Notifier", (480.0, 560.0), SettingsState::new, view)
    });
}

/// Opens the About window.
pub fn run_about() {
    rune::run(AppSpec::<()> {
        ..AppSpec::new("About Pacman Notifier", (420.0, 220.0), || (), about_view)
    });
}

fn about_view(_s: &(), cx: &mut Cx<()>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let accent = tok::accent(0, dark);
    let brand = color_srgb(0xd3, 0x2f, 0x2f);

    col()
        .key("root")
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(14.0)
        .fill(t.bg)
        .child(
            row()
                .key("header")
                .w_full()
                .gap(14.0)
                .center_y()
                .child(icon(&APP_ICON, 48.0).color(brand))
                .child(
                    col()
                        .gap(2.0)
                        .grow(1.0)
                        .child(text("Pacman Notifier").font(type_::TITLE).color(t.text))
                        .child(
                            text("Pacman update notifier for the system tray")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                        .child(
                            text("Arch / pacman / StatusNotifierItem")
                                .font(type_::LABEL)
                                .color(t.text_secondary),
                        )
                        .child(
                            el()
                                .key("repo-link")
                                .on_press(|_: &mut (), tx: &mut Tx| {
                                    let _ = tx.open_url(REPOSITORY);
                                })
                                .child(text(REPOSITORY).font(type_::LABEL).color(accent)),
                        ),
                )
                .child(
                    text(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .key("footer")
                .w_full()
                .justify_end()
                .child(
                    el()
                        .key("button-ok")
                        .h(32.0)
                        .px(14.0)
                        .radius(radius::SM)
                        .center()
                        .fill(accent)
                        .on_press(|_: &mut (), tx: &mut Tx| tx.close_window())
                        .child(text("OK").font(type_::LABEL).color(t.bg)),
                ),
        )
}

fn view(s: &SettingsState, cx: &mut Cx<SettingsState>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let accent = tok::accent(0, dark);
    let brand = color_srgb(0xd3, 0x2f, 0x2f);

    col()
        .key("root")
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(14.0)
        .fill(t.bg)
        .child(header(t, brand))
        .child(section(
            t,
            "Checking",
            vec![interval_row(s, t, accent)],
        ))
        .child(section(
            t,
            "Alerts & menu",
            vec![
                check_row("notify", "Notify about updates", s.config.notify, t, accent, |s| {
                    s.config.notify = !s.config.notify
                }),
                check_row(
                    "show-list",
                    "Show package list in menu",
                    s.config.show_package_list,
                    t,
                    accent,
                    |s| s.config.show_package_list = !s.config.show_package_list,
                ),
                max_packages_row(s, t),
                ignored_row(s, t),
                check_row("aur", "Include AUR updates (paru/yay)", s.config.aur, t, accent, |s| {
                    s.config.aur = !s.config.aur
                }),
            ],
        ))
        .child(section(
            t,
            "Session",
            vec![check_row(
                "autostart",
                "Start automatically with the session",
                s.autostart,
                t,
                accent,
                |s| s.autostart = !s.autostart,
            )],
        ))
        .child(el().grow(1.0))
        .child(footer(t, accent))
}

fn header(t: Theme, brand: Color) -> El {
    row()
        .key("header")
        .w_full()
        .gap(12.0)
        .center_y()
        .child(icon(&APP_ICON, 40.0).color(brand))
        .child(text("Pacman Notifier").font(type_::TITLE).color(t.text))
        .child(el().grow(1.0))
        .child(
            text(format!("v{}", env!("CARGO_PKG_VERSION")))
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
}

fn section(t: Theme, title: &'static str, rows: Vec<El>) -> El {
    let mut body = col().key(format!("body-{title}")).w_full().gap(6.0);
    for row in rows {
        body = body.child(row);
    }
    col()
        .key(format!("section-{title}"))
        .w_full()
        .gap(8.0)
        .child(text(title).font(type_::LABEL).color(t.text_secondary))
        .child(body)
}

fn interval_row(s: &SettingsState, t: Theme, accent: Color) -> El {
    let mut presets = row().key("presets").gap(6.0);
    for (label, secs) in PRESETS {
        let selected = s.interval.text.trim() == secs.to_string();
        presets = presets.child(
            el()
                .key(format!("preset-{secs}"))
                .h(26.0)
                .px(10.0)
                .radius(radius::SM)
                .center()
                .fill(if selected { accent } else { t.card })
                .on_press(move |s: &mut SettingsState| s.interval.text = secs.to_string())
                .child(
                    text(label)
                        .font(type_::LABEL)
                        .color(if selected { t.bg } else { t.text }),
                ),
        );
    }
    col()
        .key("interval")
        .w_full()
        .gap(8.0)
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(text("Check every").font(type_::LABEL).color(t.text_secondary))
                .child(presets),
        )
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(text("Custom (seconds)").font(type_::LABEL).color(t.text_secondary))
                .child(
                    text_input(&s.interval, type_::LABEL)
                        .key("interval-input")
                        .w(120.0)
                        .h(26.0)
                        .px(8.0)
                        .radius(radius::SM)
                        .fill(t.control_off),
                ),
        )
}

fn check_row(
    key: &'static str,
    label: &'static str,
    checked: bool,
    t: Theme,
    accent: Color,
    toggle: impl Fn(&mut SettingsState) + 'static,
) -> El {
    let mark = if checked {
        icon(&CHECK, 12.0).color(t.bg)
    } else {
        el().size(12.0, 12.0)
    };
    let box_ = el()
        .size(18.0, 18.0)
        .radius(4.0)
        .center()
        .fill(if checked { accent } else { t.control_off })
        .child(mark);
    row()
        .key(key)
        .h(34.0)
        .px(12.0)
        .gap(10.0)
        .center_y()
        .radius(radius::SM)
        .fill(t.card)
        .on_press(move |s: &mut SettingsState| toggle(s))
        .child(box_)
        .child(text(label).font(type_::LABEL).color(t.text))
}

fn max_packages_row(s: &SettingsState, t: Theme) -> El {
    row()
        .key("max-packages")
        .h(34.0)
        .px(12.0)
        .gap(10.0)
        .center_y()
        .radius(radius::SM)
        .fill(t.card)
        .child(text("Max packages in menu (0 = all)").font(type_::LABEL).color(t.text))
        .child(el().grow(1.0))
        .child(
            text_input(&s.max_packages, type_::LABEL)
                .key("max-packages-input")
                .w(72.0)
                .h(26.0)
                .px(8.0)
                .radius(radius::SM)
                .fill(t.control_off),
        )
}

fn ignored_row(s: &SettingsState, t: Theme) -> El {
    row()
        .key("ignored")
        .h(34.0)
        .px(12.0)
        .gap(10.0)
        .center_y()
        .radius(radius::SM)
        .fill(t.card)
        .child(text("Ignored packages").font(type_::LABEL).color(t.text))
        .child(
            text_input(&s.ignored, type_::LABEL)
                .key("ignored-input")
                .grow(1.0)
                .h(26.0)
                .px(8.0)
                .radius(radius::SM)
                .fill(t.control_off),
        )
}

fn footer(t: Theme, accent: Color) -> El {
    row()
        .key("footer")
        .w_full()
        .justify_end()
        .center_y()
        .gap(8.0)
        .child(button("Cancel", false, t, accent, |_, tx| tx.close_window()))
        .child(button("Save", true, t, accent, |s, tx| {
            s.save();
            tx.close_window();
        }))
}

fn button(
    label: &'static str,
    primary: bool,
    t: Theme,
    accent: Color,
    on_press: impl Fn(&mut SettingsState, &mut Tx) + 'static,
) -> El {
    el()
        .key(format!("button-{label}"))
        .h(32.0)
        .px(14.0)
        .radius(radius::SM)
        .center()
        .fill(if primary { accent } else { t.card })
        .on_press(move |s: &mut SettingsState, tx: &mut Tx| on_press(s, tx))
        .child(
            text(label)
                .font(type_::LABEL)
                .color(if primary { t.bg } else { t.text }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn runtime() -> Runtime<SettingsState> {
        let mut rt = Runtime::new(
            SettingsState::new(),
            view,
            (480.0, 520.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt
    }

    fn click(rt: &mut Runtime<SettingsState>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} not found"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }

    #[test]
    fn clicking_a_checkbox_toggles_state() {
        let mut rt = runtime();
        let before = rt.state.config.notify;
        click(&mut rt, "notify");
        assert_ne!(rt.state.config.notify, before);
    }

    #[test]
    fn preset_sets_the_interval_text() {
        let mut rt = runtime();
        click(&mut rt, "preset-900");
        assert_eq!(rt.state.interval.text, "900");
    }
}
