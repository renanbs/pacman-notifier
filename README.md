# Pacman Notifier

Pacman update notifier for Arch Linux that lives in the system tray
(StatusNotifierItem over D-Bus), supporting KDE, GNOME, Cinnamon, XFCE, LXQt,
MATE and bars such as Waybar on Hyprland/Sway.

<p align="center">
  <img src="assets/pacman-updates.png" width="96" alt="Red Pac-Man with a wide-open mouth: updates available">
  <img src="assets/pacman-ok.png" width="96" alt="Green Pac-Man with a nearly closed mouth: up to date">
</p>

## Features

- **Tray icon with clear states.** Red Pac-Man with a wide-open mouth when
  updates are pending, green with a nearly closed mouth when up to date. The
  state is readable by shape, not only by color. The icon chomps while a check
  is running.
- **Safe update checks.** Uses `checkupdates` (from `pacman-contrib`) so the
  pacman lock is not held, falling back to `pacman -Qu` when it is not
  installed.
- **Tray menu.** Package list (with a configurable limit), "Update now",
  "Check now", "Settings…", "About" and "Quit".
- **Settings window.** Check interval (presets or custom seconds), desktop
  notifications, package list toggle, max packages shown in the menu, ignored
  packages, optional AUR checking (`paru`/`yay`), autostart, and the "Update
  now" action (Auto by distro, Garuda Update, Pamac, terminal `pacman -Syu`,
  or AUR helper `paru`/`yay`). The tray menu also offers Garuda Toolbox on
  Garuda only; Auto runs `garuda-update` in a terminal there. Legacy
  `update_action = "garuda-toolbox"` values are treated as `auto`.
- **About window.** App icon, version and a clickable GitHub link.
- **Desktop notifications.** Sent when the set of pending updates changes (also
  works without a tray, e.g. plain GNOME).
- **Autostart.** Standard XDG autostart entry, toggled from settings.

## Screenshots

<p align="center">
  <img src="assets/screenshot-tray-menu.png" width="340" alt="Tray menu on KDE Plasma (Garuda)">
  <img src="assets/screenshot-settings.png" width="430" alt="Settings window">
  <img src="assets/screenshot-about.png" width="360" alt="About window">
</p>

- **Tray menu:** update count, package list, "Update now", "Check now",
  "Settings…", "About" and "Quit" (shown on KDE Plasma/Garuda).
- **Settings:** configure check interval, notifications, menu/package options,
  ignored packages, AUR checks and autostart. "Save" applies immediately.
- **About:** quick app info with the version and the project link.

## Compatibility

| Environment | Tray |
|---|---|
| KDE Plasma | native SNI |
| GNOME | requires the AppIndicator extension (otherwise: notifications) |
| Cinnamon | SNI |
| XFCE (4.16+) | SNI |
| LXQt / MATE | SNI |
| Hyprland / Sway / i3 | through a bar with an SNI tray (e.g. Waybar) |

The protocol used is StatusNotifierItem, so any SNI host works.

## Requirements

- Arch Linux (or a derivative) with `pacman`
- `pacman-contrib` for `checkupdates` (recommended)

## Installation

### From source

```sh
cargo build --release
./target/release/pacman-notifier
```

### Local package (Arch)

There is no AUR package; a PKGBUILD is kept in `packaging/aur` for local
installs:

```sh
cd packaging/aur
makepkg -si
```

The package installs the binary, hicolor app icons and a desktop entry
(`pacman-notifier.desktop`).

## Usage

```
pacman-notifier [--once] [--interval SECONDS] [--settings] [--about]
```

- `--once`: check once, print the result and exit.
- `--interval SECONDS`: interval between checks (overrides the config file).
- `--settings`: open the settings window.
- `--about`: open the about window.

## Configuration

`~/.config/pacman-notifier/config.toml` (or
`$XDG_CONFIG_HOME/pacman-notifier/config.toml`):

```toml
interval_secs = 3600        # minimum 60
notify = true              # desktop notifications
show_package_list = true   # package submenu
max_packages_in_menu = 10  # 0 = show all
ignored = "linux, firefox"  # packages that do not count as updates
aur = false                # include AUR updates (paru/yay)
update_action = "auto"     # auto, garuda-update, pamac, pacman-terminal, aur-helper
```

Everything is also editable from the settings window, applied immediately.

Terminal update actions escalate with the first available tool: `run0`,
`pkexec`, then `sudo`.

Autostart uses the standard XDG entry
`~/.config/autostart/pacman-notifier.desktop`, toggled from the settings window.

## Development

```sh
cargo test
```

The settings and about windows are built with
[Rune](https://github.com/anomalyco/rune), pinned to a `dev` revision in
`Cargo.toml`.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

MIT
