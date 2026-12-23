mod autostart;
mod checker;
mod config;
mod dialogs;
mod icon;
mod tray;
mod ui;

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
}

enum Action {
    Check,
    Settings,
    Config(Config),
    About,
    Quit,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = parse_args()?;
    if options.settings {
        return ui::run_settings().map_err(Into::into);
    }
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(daemon(options))
}

fn parse_args() -> Result<Options, Box<dyn std::error::Error>> {
    let mut options = Options { once: false, interval_override: None, settings: false };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--once" => options.once = true,
            "--settings" => options.settings = true,
            "--interval" => {
                i += 1;
                let secs: u64 = args
                    .get(i)
                    .ok_or("--interval precisa de um valor em segundos")?
                    .parse()?;
                if secs == 0 {
                    return Err("--interval deve ser maior que zero".into());
                }
                options.interval_override = Some(Duration::from_secs(secs));
            }
            "--help" | "-h" => {
                println!(
                    "pacman-notifier [--once] [--interval SEGUNDOS] [--settings]\n\n  \
                     --once              verifica uma vez, imprime o resultado e sai\n  \
                     --interval SEGUNDOS intervalo entre verificações (sobrepõe o config.toml)\n  \
                     --settings          abre a tela de configuração"
                );
                std::process::exit(0);
            }
            other => return Err(format!("argumento desconhecido: {other}").into()),
        }
        i += 1;
    }
    Ok(options)
}

async fn daemon(options: Options) -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Config::load();
    let mut interval = Duration::from_secs(config.interval_secs);
    if let Some(override_interval) = options.interval_override {
        interval = override_interval;
    }

    if options.once {
        let updates = checker::check_updates()?;
        for u in &updates {
            println!("{}", u.label());
        }
        println!("{} atualização(ões)", updates.len());
        return Ok(());
    }

    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel();

    let tray = Tray {
        updates: Vec::new(),
        last_check: None,
        checking: false,
        checking_phase: 0,
        config: config.clone(),
        cmd_tx: cmd_tx.clone(),
    };
    let handle = match tray.spawn().await {
        Ok(handle) => Some(handle),
        Err(ksni::Error::WontShow) => {
            eprintln!("sem bandeja StatusNotifierItem nesta sessão; usando apenas notificações");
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
                Some(Command::Settings) => Action::Settings,
                Some(Command::Config(new)) => Action::Config(new),
                Some(Command::About) => Action::About,
                Some(Command::Quit) | None => Action::Quit,
            },
        };
        match action {
            Action::Quit => break,
            Action::Settings => {
                open_settings_window().await;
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
            Action::Config(new) => {
                config = new;
                if let Err(e) = config.save() {
                    eprintln!("não foi possível salvar a configuração: {e}");
                }
                continue;
            }
            Action::About => {
                let _ = tokio::task::spawn_blocking(dialogs::show_about).await;
                continue;
            }
            Action::Check => {}
        }

        set_checking(&handle, true).await;
        let animation = start_animation(&handle);
        let result = tokio::task::spawn_blocking(checker::check_updates).await;
        if let Some(animation) = animation {
            animation.abort();
        }
        let updates = match result {
            Ok(Ok(updates)) => updates,
            Ok(Err(e)) => {
                eprintln!("verificação falhou: {e}");
                set_checking(&handle, false).await;
                continue;
            }
            Err(e) => {
                eprintln!("verificação falhou: {e}");
                set_checking(&handle, false).await;
                continue;
            }
        };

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

/// Runs the settings window as a child process: the GUI event loop must not
/// share the main thread with the async runtime.
async fn open_settings_window() {
    let Ok(exe) = std::env::current_exe() else {
        eprintln!("não foi possível localizar o executável para abrir a configuração");
        return;
    };
    let status = tokio::task::spawn_blocking(move || {
        std::process::Command::new(exe).arg("--settings").status()
    })
    .await;
    match status {
        Ok(Ok(status)) if status.success() => {}
        Ok(Ok(status)) => eprintln!("tela de configuração saiu com {status}"),
        Ok(Err(e)) => eprintln!("falha ao abrir a tela de configuração: {e}"),
        Err(e) => eprintln!("falha ao abrir a tela de configuração: {e}"),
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
    let _ = tokio::task::spawn_blocking(move || {
        notify_rust::Notification::new()
            .appname("Pacman Notifier")
            .summary(&format!("{count} atualização(ões) do pacman"))
            .body(&body)
            .icon("pacman")
            .show()
    })
    .await;
}
