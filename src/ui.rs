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

static ARCH_ICON: Icon = Icon {
    name: "distro-arch",
    view: 16.0,
    body: r#"<path d="M8 1C7.1 3.2 6.5 4.6 5.5 6.8c.6.7 1.4 1.5 2.7 2.4-1.4-.6-2.3-1.1-3-1.7C3.9 10.4 2 14 0 16c2.1-1.2 3.7-2 5.2-2.3-.1-.3-.1-.6-.1-.9 0-.9.5-1.6 1.1-1.6.6 0 1.1.7 1.1 1.6 0 .3 0 .6-.1.9 1.5.3 3.1 1.1 5.3 2.3-.4-.8-.8-1.5-1.3-2.1-.6-.5-1.3-1.1-2.7-1.8 1-.2 1.6-.5 2.2-.8C7.1 4.5 6.8 3.4 8 1z" fill="currentColor"/>"#,
};

static MANJARO_ICON: Icon = Icon {
    name: "distro-manjaro",
    view: 16.0,
    body: r#"<path d="M1.5 1.5h3.8v13H1.5zM6.1 1.5h3.8v8.2H6.1zM10.7 1.5h3.8v4.2h-3.8zM6.1 10.5h8.4v4H6.1z" fill="currentColor"/>"#,
};

static GARUDA_ICON: Icon = Icon {
    name: "distro-garuda",
    view: 512.0,
    body: r#"<path d="M218.555 69.437C146.307 141.238 73.195 214.051 2.134 285.873c50.674 50.797 103.481 104.25 154.783 155.641l158.44.519 133.756-133.368-290.409-.257-32.2 32.5 243.058.519-67.516 67.512H170.378L48.237 286.798 232.776 102.263h132.686L467.13 203.907l-158.377-.194v-44.745l-77.709 77.713h245.344v44.373l32.746-32.746-.072-48.671L378.945 69.461z" fill="currentColor"/>"#,
};

static GENERIC_LINUX_ICON: Icon = Icon {
    name: "distro-linux",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="5.5" fill="none" stroke="currentColor" stroke-width="1.2"/><path d="M5.2 7.2a.7.7 0 1 0 0-.1zm4.2 0a.7.7 0 1 0 0-.1zM6 10c.6.8 1.3 1.2 2 1.2s1.4-.4 2-1.2" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round"/>"#,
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
use crate::distro::{self, DistroInfo, DistroKind};
use crate::updater::UpdateAction;

const REPOSITORY: &str = "https://github.com/renanbs/pacman-notifier";
const PRESETS: [(&str, u64); 4] = [("15 min", 900), ("1 h", 3600), ("6 h", 21600), ("24 h", 86400)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    General,
    Update,
}

struct SettingsState {
    config: Config,
    autostart: bool,
    interval: TextEdit,
    ignored: TextEdit,
    max_packages: TextEdit,
    tab: Tab,
    distro: DistroInfo,
    update_action: UpdateAction,
}

impl SettingsState {
    fn new() -> Self {
        let config = Config::load();
        let interval = TextEdit::new(config.interval_secs.to_string());
        let ignored = TextEdit::new(config.ignored.join(", "));
        let max_packages = TextEdit::new(config.max_packages_in_menu.to_string());
        let update_action = UpdateAction::from_config(&config.update_action);
        Self {
            config,
            autostart: autostart::is_enabled(),
            interval,
            ignored,
            max_packages,
            tab: Tab::General,
            distro: distro::detect(),
            update_action,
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
        self.config.update_action = self.update_action.config_value().to_string();
        let _ = self.config.save();
        let _ = autostart::set_enabled(self.autostart);
    }
}

/// Opens the settings window. Changes are saved when the user clicks "Save".
pub fn run_settings() {
    rune::run(AppSpec::<SettingsState> {
        ..AppSpec::new("Pacman Notifier", (500.0, 600.0), SettingsState::new, view)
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

    let content = match s.tab {
        Tab::General => general_tab(s, t, accent),
        Tab::Update => update_tab(s, t, accent),
    };

    col()
        .key("root")
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(14.0)
        .fill(t.bg)
        .child(header(t, brand))
        .child(tab_bar(s.tab, t, accent))
        .child(content)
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

fn tab_bar(selected: Tab, t: Theme, accent: Color) -> El {
    row()
        .key("tabs")
        .w_full()
        .gap(6.0)
        .child(tab_button("tab-general", "General", Tab::General, selected, t, accent))
        .child(tab_button("tab-update", "Update", Tab::Update, selected, t, accent))
}

fn tab_button(key: &'static str, label: &'static str, tab: Tab, selected: Tab, t: Theme, accent: Color) -> El {
    let active = tab == selected;
    el()
        .key(key)
        .h(30.0)
        .px(14.0)
        .radius(radius::SM)
        .center()
        .fill(if active { accent } else { t.card })
        .on_press(move |s: &mut SettingsState| s.tab = tab)
        .child(text(label).font(type_::LABEL).color(if active { t.bg } else { t.text }))
}

fn general_tab(s: &SettingsState, t: Theme, accent: Color) -> El {
    col()
        .key("tab-content-general")
        .w_full()
        .gap(14.0)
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
}

fn update_tab(s: &SettingsState, t: Theme, accent: Color) -> El {
    let resolved = s.update_action.resolve(&s.distro, s.config.aur);
    let resolved_label = format!("Auto will use: {}", resolved.label());
    col()
        .key("tab-content-update")
        .w_full()
        .gap(14.0)
        .child(section(
            t,
            "Detected distro",
            vec![distro_row(&s.distro, t)],
        ))
        .child(section(
            t,
            "Update now action",
            {
                let mut rows: Vec<El> = Vec::new();
                for action in UpdateAction::ALL {
                    rows.push(action_row(action, s.update_action, t, accent));
                }
                rows.push(
                    row()
                        .key("update-action-resolved")
                        .px(12.0)
                        .child(text(resolved_label).font(type_::LABEL).color(t.text_secondary)),
                );
                rows
            },
        ))
}

fn distro_row(distro: &DistroInfo, t: Theme) -> El {
    let (icon_data, icon_color) = distro_icon(distro, t);
    row()
        .key("distro-detected")
        .h(44.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .radius(radius::SM)
        .fill(t.card)
        .child(icon(icon_data, 24.0).color(icon_color))
        .child(
            col()
                .gap(2.0)
                .child(text(distro.display_name().to_string()).font(type_::LABEL).color(t.text))
                .child(text(distro_detail(distro)).font(type_::LABEL).color(t.text_secondary)),
        )
}

fn distro_detail(distro: &DistroInfo) -> String {
    let id = if distro.id.is_empty() { "unknown" } else { distro.id.as_str() };
    let like = if distro.id_like.is_empty() { "-" } else { distro.id_like.as_str() };
    format!("id: {id} · id_like: {like}")
}

fn distro_icon(distro: &DistroInfo, t: Theme) -> (&'static Icon, Color) {
    match distro.kind() {
        DistroKind::Garuda => (&GARUDA_ICON, color_srgb(0x4d, 0xb8, 0xff)),
        DistroKind::Manjaro => (&MANJARO_ICON, color_srgb(0x35, 0xbf, 0x5c)),
        DistroKind::Arch => (&ARCH_ICON, color_srgb(0x17, 0x93, 0xd1)),
        DistroKind::Other => (&GENERIC_LINUX_ICON, t.text_secondary),
    }
}

fn action_row(action: UpdateAction, selected: UpdateAction, t: Theme, accent: Color) -> El {
    let active = action == selected;
    let dot = if active {
        el().size(8.0, 8.0).radius(4.0).fill(t.bg)
    } else {
        el().size(8.0, 8.0)
    };
    let ring = el()
        .size(18.0, 18.0)
        .radius(9.0)
        .center()
        .fill(if active { accent } else { t.control_off })
        .child(dot);

    row()
        .key(format!("action-{}", action.config_value()))
        .h(42.0)
        .px(12.0)
        .gap(10.0)
        .center_y()
        .radius(radius::SM)
        .fill(t.card)
        .on_press(move |s: &mut SettingsState| s.update_action = action)
        .child(ring)
        .child(
            col()
                .gap(1.0)
                .child(text(action.label()).font(type_::LABEL).color(t.text))
                .child(text(action.description()).font(type_::LABEL).color(t.text_secondary)),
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
            (500.0, 600.0),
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

    #[test]
    fn update_tab_shows_action_options() {
        let mut rt = runtime();
        click(&mut rt, "tab-update");
        assert_eq!(rt.state.tab, Tab::Update);
        click(&mut rt, "action-pamac");
        assert_eq!(rt.state.update_action, UpdateAction::Pamac);
    }

    #[test]
    fn update_selector_does_not_offer_garuda_toolbox() {
        let mut rt = runtime();
        click(&mut rt, "tab-update");
        assert!(
            !UpdateAction::ALL
                .iter()
                .any(|action| action.config_value() == "garuda-toolbox")
        );

        click(&mut rt, "action-aur-helper");
        assert_eq!(rt.state.update_action, UpdateAction::AurHelper);
        rt.state.config.update_action = rt.state.update_action.config_value().to_string();
        assert_eq!(rt.state.config.update_action, "aur-helper");
    }
}
