# Changelog

## [0.3.0] - 2026-12-23

### Added
- "Update now" tray action to launch the system update flow.
- Settings "Update" tab showing the detected distro and a configurable update action (Auto, Garuda Toolbox, Garuda Update, Pamac, or terminal `pacman -Syu`).

### Changed
- Terminal update actions escalate with the first available tool (`run0`, `pkexec`, `sudo`) instead of hardcoding `sudo`.

### Fixed
- Notification icon is sent as a PNG file path, so it renders even without an installed icon theme entry (previously a broken icon).

## [0.2.0] - 2026-12-23

### Added
- AUR update checking (optional, via `paru`/`yay`) with a settings toggle.
- Menu limit for the package list (`max_packages_in_menu`, `0` = show all) and a "… and N more" entry when the list is trimmed.
- Interval presets in the settings window (15 min / 1 h / 6 h / 24 h) plus a custom seconds field.
- About window rebuilt with Rune (icon, version, clickable GitHub link).
- Application icon installed as hicolor PNGs and a system desktop entry (`pacman-notifier.desktop`).
- CHANGELOG and README screenshots.

### Changed
- UI translated to English and settings window migrated from eframe/egui to Rune.
- Tray icon redrawn: dark outline for panel contrast, pellets on the "updates" state, and a small idle mouth on the "up to date" state so it keeps the Pac-Man silhouette at small sizes.
- Settings header shows the app icon on the left and the version on the right; the GitHub link was removed from the settings footer.
- Autostart desktop entry uses the `pacman-notifier` icon name and English text.

### Fixed
- "Settings…" tray action opens the settings window directly.

## [0.1.0] - 2026-12-23

### Added
- Pacman update notifier with a StatusNotifierItem tray icon.
- Pac-Man icon states: red/open mouth for updates, green/closed mouth for up to date, with a chomp animation while checking.
- Tray menu with package list, check now, settings, and about.
- Settings window (interval, notifications, package list, ignored packages, autostart).
- Desktop notifications on update-set changes.
- `checkupdates`/`pacman -Qu` checking, periodic timer, and `--once`/`--interval`/`--settings` CLI.
