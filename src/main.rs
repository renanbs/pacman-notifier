mod autostart;
mod checker;
mod config;
mod distro;
mod icon;
mod tray;
mod ui;
mod updater;

use std::time::{Duration, Instant};

use ksni::TrayMethods;
use tokio::sync::mpsc;

use crate::checker::Update;
use crate::config::Config;
use crate::tray::{Command, Tray};

const ANIMATION_FRAME: Duration = Duration::from_millis(120);

struct Options {
    once: bool,
    interval_override: Option<Duration>,
    settings: bool,
    about: bool,
}

enum Action {
    Check,
    UpdateNow,
    OpenGarudaToolbox,
    Settings,
    About,
    Quit,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = parse_args()?;
    if options.settings {
        ui::run_settings();
        return Ok(());
    }
    if options.about {
        ui::run_about();
        return Ok(());
    }
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(daemon(options))
}

fn parse_args() -> Result<Options, Box<dyn std::error::Error>> {
    let mut options = Options { once: false, interval_override: None, settings: false, about: false };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--once" => options.once = true,
            "--settings" => {
                // everything after it belongs to Rune (e.g. --snap for headless renders)
                options.settings = true;
                return Ok(options);
            }
            "--about" => {
                // everything after it belongs to Rune (e.g. --snap for headless renders)
                options.about = true;
                return Ok(options);
            }
            "--interval" => {
                i += 1;
                let secs: u64 = args
                    .get(i)
                    .ok_or("--interval needs a value in seconds")?
                    .parse()?;
                if secs == 0 {
                    return Err("--interval must be greater than zero".into());
                }
                options.interval_override = Some(Duration::from_secs(secs));
            }
            "--help" | "-h" => {
                println!(
                    "pacman-notifier [--once] [--interval SECONDS] [--settings] [--about]\n\n  \
                     --once              check once, print the result and exit\n  \
                     --interval SECONDS  interval between checks (overrides config.toml)\n  \
                     --settings          open the settings window\n  \
                     --about             open the about window"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
        i += 1;
    }
    Ok(options)
}

async fn daemon(options: Options) -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Config::load();
    let distro = distro::detect();
    let mut interval = Duration::from_secs(config.interval_secs);
    if let Some(override_interval) = options.interval_override {
        interval = override_interval;
    }

    if options.once {
        let updates = checker::check_all(config.aur)?;
        for u in &updates {
            println!("{}", u.label());
        }
        match updates.len() {
            1 => println!("1 update"),
            n => println!("{n} updates"),
        }
        return Ok(());
    }

    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel();

    let tray = Tray {
        updates: Vec::new(),
        last_check: None,
        checking: false,
        checking_phase: 0,
        config: config.clone(),
        distro_kind: distro.kind(),
        cmd_tx: cmd_tx.clone(),
    };
    let handle = match tray.spawn().await {
        Ok(handle) => Some(handle),
        Err(ksni::Error::WontShow) => {
            eprintln!("no StatusNotifierItem tray in this session; notifications only");
            None
        }
        Err(e) => return Err(e.into()),
    };

    let mut ticker = tokio::time::interval(interval);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut last_signature: Option<Vec<String>> = None;

    loop {
        let action = tokio::select! {
            _ = ticker.tick() => Action::Check,
            cmd = cmd_rx.recv() => match cmd {
                Some(Command::CheckNow) => Action::Check,
                Some(Command::UpdateNow) => Action::UpdateNow,
                Some(Command::OpenGarudaToolbox) => Action::OpenGarudaToolbox,
                Some(Command::Settings) => Action::Settings,
                Some(Command::About) => Action::About,
                Some(Command::Quit) | None => Action::Quit,
            },
        };
        match action {
            Action::Quit => break,
            Action::UpdateNow => {
                let action = updater::UpdateAction::from_config(&config.update_action);
                if let Err(e) = updater::run_action(action, &distro, config.aur) {
                    eprintln!("update action failed: {e}");
                }
                continue;
            }
            Action::OpenGarudaToolbox => {
                if let Err(e) = updater::open_garuda_toolbox() {
                    eprintln!("could not open Garuda Toolbox: {e}");
                }
                continue;
            }
            Action::Settings => {
                open_window("--settings", "settings").await;
                let new_config = Config::load();
                if new_config.interval_secs != config.interval_secs {
                    interval = Duration::from_secs(new_config.interval_secs);
                    ticker = tokio::time::interval(interval);
                    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                }
                config = new_config;
                if let Some(handle) = &handle {
                    let config = config.clone();
                    handle.update(move |tray| tray.config = config).await;
                }
                continue;
            }
            Action::About => {
                open_window("--about", "about").await;
                continue;
            }
            Action::Check => {}
        }

        set_checking(&handle, true).await;
        let animation = start_animation(&handle);
        let aur = config.aur;
        let result = tokio::task::spawn_blocking(move || checker::check_all(aur)).await;
        if let Some(animation) = animation {
            animation.abort();
        }
        let mut updates = match result {
            Ok(Ok(updates)) => updates,
            Ok(Err(e)) => {
                eprintln!("check failed: {e}");
                set_checking(&handle, false).await;
                continue;
            }
            Err(e) => {
                eprintln!("check failed: {e}");
                set_checking(&handle, false).await;
                continue;
            }
        };

        updates.retain(|update| !config.ignored.contains(&update.name));

        let signature: Vec<String> = updates.iter().map(Update::signature).collect();
        if config.notify && last_signature.as_ref() != Some(&signature) && !updates.is_empty() {
            notify(updates.clone()).await;
        }

        if let Some(handle) = &handle {
            let updates = updates.clone();
            handle
                .update(move |tray| {
                    tray.updates = updates;
                    tray.last_check = Some(Instant::now());
                    tray.checking = false;
                })
                .await;
        }

        last_signature = Some(signature);
    }

    if let Some(handle) = &handle {
        handle.shutdown().await;
    }
    Ok(())
}

/// Runs a GUI window as a child process: the GUI event loop must not share the
/// main thread with the async runtime.
async fn open_window(flag: &'static str, name: &'static str) {
    let Ok(exe) = std::env::current_exe() else {
        eprintln!("could not locate the executable to open {name}");
        return;
    };
    let status = tokio::task::spawn_blocking(move || {
        std::process::Command::new(exe).arg(flag).status()
    })
    .await;
    match status {
        Ok(Ok(status)) if status.success() => {}
        Ok(Ok(status)) => eprintln!("{name} window exited with {status}"),
        Ok(Err(e)) => eprintln!("failed to open the {name} window: {e}"),
        Err(e) => eprintln!("failed to open the {name} window: {e}"),
    }
}

async fn set_checking(handle: &Option<ksni::Handle<Tray>>, checking: bool) {
    if let Some(handle) = handle {
        handle.update(|tray| tray.checking = checking).await;
    }
}

/// Chomps the icon while a check runs; aborted when the check finishes.
fn start_animation(handle: &Option<ksni::Handle<Tray>>) -> Option<tokio::task::JoinHandle<()>> {
    let handle = handle.clone()?;
    Some(tokio::spawn(async move {
        let mut ticker = tokio::time::interval(ANIMATION_FRAME);
        let mut phase = 0u8;
        loop {
            ticker.tick().await;
            let current = phase;
            if handle.update(move |tray| tray.checking_phase = current).await.is_none() {
                break;
            }
            phase = phase.wrapping_add(1);
        }
    }))
}

async fn notify(updates: Vec<Update>) {
    let count = updates.len();
    let mut body = updates
        .iter()
        .take(5)
        .map(Update::label)
        .collect::<Vec<_>>()
        .join("\n");
    if count > 5 {
        body.push_str(&format!("\n… e mais {}", count - 5));
    }
    // Best effort: a session without a notification daemon must not kill us.
    let summary = match count {
        1 => "1 pacman update".to_string(),
        n => format!("{n} pacman updates"),
    };
    let icon = icon::notification_icon_path();
    let _ = tokio::task::spawn_blocking(move || {
        let mut notification = notify_rust::Notification::new();
        notification
            .appname("Pacman Notifier")
            .summary(&summary)
            .body(&body);
        match icon {
            Some(path) => notification.icon(&path.to_string_lossy()),
            None => notification.icon("pacman-notifier"),
        };
        notification.show()
    })
    .await;
}
